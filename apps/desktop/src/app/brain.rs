//! Questions to the model the user chose, and to no other.
use super::App;
use kaleido_application::{AssistantEvent, Brain, BrainError, LocalModel, consult};
use kaleido_brain::Brains;
use kaleido_domain::{BrainProvider, BrainSettings, Mind, Prompt, Question, Questionnaire};
use std::rc::Rc;

/// Whether the chosen model answers.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Trial {
    /// Not tried.
    #[default]
    None,
    /// Asking.
    Running,
    /// It answered.
    Works,
    /// Why it did not.
    Failed(String),
}

/// What is known about the chosen model.
#[derive(Default)]
pub struct Part {
    /// Whether the key of the host is saved.
    pub has_key: bool,
    /// Models the provider offers.
    pub models: Vec<String>,
    /// Last try.
    pub trial: Trial,
}

/// This app knows no model of the computer itself; Ollama and the like are servers.
struct Nobody;

impl LocalModel for Nobody {
    async fn fill(&self, _form: &Questionnaire) -> Option<Vec<Vec<String>>> {
        None
    }
    async fn write(&self, _prompt: &Prompt) -> Result<String, BrainError> {
        Err(BrainError::NotReady)
    }
}

impl App {
    fn brain_settings(&self) -> BrainSettings {
        self.engine.borrow().settings().brain.clone()
    }

    pub(super) fn is_brain_ready(&self) -> bool {
        let settings = self.brain_settings();
        match settings.provider {
            BrainProvider::Off | BrainProvider::OnDevice => false,
            BrainProvider::ClaudeCode => true,
            BrainProvider::Claude | BrainProvider::Compatible => settings.host().is_some() && !settings.model().is_empty() && (self.brain.borrow().has_key || settings.is_local()),
        }
    }

    pub(super) fn mind(&self) -> Mind {
        Mind::of(self.brain_settings().provider, false, self.is_brain_ready())
    }

    pub(super) fn consult(self: &Rc<Self>, attempt: u64, question: Question) {
        let (text, about_copied) = (question.text.clone(), question.copied.is_some());
        let prompt = self.engine.borrow_mut().ask(question);
        let key = self.key();
        self.later(async move { consult(&Brains, &Nobody, &prompt, &key.await).await }, move |app, answer| {
            let event = match answer {
                Ok(answer) => AssistantEvent::Answered { attempt, reply: app.engine.borrow_mut().answer(text, &answer, about_copied) },
                Err(error) => AssistantEvent::AnswerFailed { attempt, reason: app.explain_brain(&error) },
            };
            app.tell(event);
        });
    }

    /// Reads the key of the chosen host when it is needed; empty when it needs none.
    fn key(&self) -> impl Future<Output = String> + Send + 'static {
        let host = self.brain_settings().host().filter(|_| self.brain.borrow().has_key);
        let secrets = self.system.secrets.clone();
        let reading = self.runtime.spawn_blocking(move || host.and_then(|host| secrets.read(&host)).unwrap_or_default());
        async move { reading.await.unwrap_or_default() }
    }

    /// Looks whether the key of the chosen host is saved.
    pub(super) fn look_for_key(self: &Rc<Self>) {
        self.brain.borrow_mut().has_key = false;
        let Some(host) = self.brain_settings().host() else { return };
        let (secrets, name) = (self.system.secrets.clone(), host.clone());
        self.aside(move || secrets.read(&name).is_some(), move |app, has_key| {
            if app.brain_settings().host().as_deref() == Some(host.as_str()) {
                app.brain.borrow_mut().has_key = has_key;
                app.refresh();
            }
        });
    }

    /// Changes who answers. A new host starts without what was known about the one before.
    pub(super) fn choose_brain(self: &Rc<Self>, change: impl FnOnce(&mut BrainSettings)) {
        let place = |settings: &BrainSettings| (settings.host(), settings.provider);
        let before = place(&self.brain_settings());
        self.prefer(|settings| change(&mut settings.brain));
        if place(&self.brain_settings()) != before {
            *self.brain.borrow_mut() = Part::default();
            self.look_for_key();
        }
        self.refresh();
    }

    /// Asks the provider for its models, and saves a new key only when it works.
    pub(super) fn try_brain(self: &Rc<Self>, new_key: Option<String>) {
        let settings = self.brain_settings();
        self.brain.borrow_mut().trial = Trial::Running;
        let (saved, secrets, host) = (self.key(), self.system.secrets.clone(), settings.host());
        let is_saving = new_key.is_some();
        let work = async move {
            let key = match new_key.clone() { Some(key) => key, None => saved.await };
            let models = Brains.models(&settings, &key).await;
            // Only a wrong key is worth nothing; a provider that is down keeps it.
            if let (Some(key), Some(host)) = (new_key, host)
                && !matches!(models, Err(BrainError::BadKey))
            {
                let saving = tokio::task::spawn_blocking(move || secrets.save(&host, &key)).await;
                if !matches!(saving, Ok(Ok(()))) {
                    return Err(None);
                }
            }
            models.map_err(Some)
        };
        self.later(work, move |app, result| {
            let trial = match &result {
                Ok(_) => Trial::Works,
                Err(Some(error)) => Trial::Failed(app.explain_brain(error)),
                Err(None) => Trial::Failed(app.words().say("The password store of this computer did not keep the key.")),
            };
            app.brain.borrow_mut().trial = trial;
            if let Ok(mut models) = result {
                models.sort();
                app.brain.borrow_mut().models = models;
            }
            if is_saving {
                app.look_for_key();
            }
            app.refresh();
        });
        self.refresh();
    }

    pub(super) fn remove_key(self: &Rc<Self>) {
        let Some(host) = self.brain_settings().host() else { return };
        let secrets = self.system.secrets.clone();
        self.aside(move || secrets.erase(&host), |app, result| {
            app.brain.borrow_mut().trial = result.map_or_else(|refusal| Trial::Failed(app.explain(&refusal)), |()| Trial::None);
            app.look_for_key();
            app.refresh();
        });
    }

    fn explain_brain(&self, error: &BrainError) -> String {
        let words = self.words();
        words.say(match error {
            BrainError::NotReady => "Finish the setup in Settings, Assistant.",
            BrainError::BadKey => "The provider did not accept the key.",
            BrainError::NoAgent => "Claude Code is not installed on this computer.",
            BrainError::SignedOut => "Claude Code has no session. Run “claude auth login” in your terminal.",
            BrainError::LimitReached => "Your account has no credit left or reached its limit.",
            BrainError::NotFound => "The provider does not know that model or address.",
            BrainError::Unreachable => "Could not reach the provider. Check your connection.",
            BrainError::Declined => "The model did not answer that.",
            BrainError::TooLong => "That is too long for this model. Try with less text.",
            BrainError::Failed(detail) => return words.fill("The provider answered: %@", &[detail]),
        })
    }
}
