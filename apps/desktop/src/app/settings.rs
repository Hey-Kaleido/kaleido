//! The settings window: every choice, applied as soon as it is made.
use super::{App, brain::Trial, fill, list, weather::Search, when, window::{draw_shapes, piece, tint}};
use crate::{calendar::length, features::weekday, platform::prefers_no_motion, ui::{AgentState, Check, Flag, Link, ModuleRow, Provider, RuleRow, SettingsPage, SettingsState, SettingsWindow, UpdateStage, WorkDay}, words::{NAMES, Words}};
use jiff::Timestamp;
use kaleido_application::{LinkState, ReleaseSource, UpdateError};
use kaleido_domain::{AppRule, BrainProvider, Module, Release, Theme, call_app_id, is_look_due};
use kaleido_updates::GithubReleases;
use slint::ComponentHandle;
use std::rc::Rc;

const CLAUDE_MODELS: [(&str, &str); 3] = [("claude-opus-5-6", "Claude Opus 5.6"), ("claude-sonnet-5-6", "Claude Sonnet 5.6"), ("claude-haiku-5-5", "Claude Haiku 5.5")];
const SERVERS: [&str; 4] = ["https://api.openai.com/v1", "https://openrouter.ai/api/v1", "http://localhost:11434/v1", "http://localhost:1234/v1"];
const PROVIDERS: [BrainProvider; 4] = [BrainProvider::Off, BrainProvider::ClaudeCode, BrainProvider::Claude, BrainProvider::Compatible];
const MODULES: [Module; 5] = [Module::Today, Module::Music, Module::Focus, Module::Presence, Module::Agents];
const IDLES: [u32; 4] = [30, 60, 120, 240];
const EXTENDS: [u32; 5] = [5, 10, 15, 30, 60];
const LENGTHS: [u32; 9] = [15, 30, 45, 60, 90, 120, 180, 240, 480];
const MOST_LENGTHS: usize = 4;
const SUPPORT: &str = "https://buy.stripe.com/fZucN66v69rX6ohf5Hg3600";
const RELEASES: &str = "https://github.com/Hey-Kaleido/kaleido/releases/latest";
/// What each system downloads.
const PACKAGE: &str = if cfg!(windows) { "Kaleido-windows-x86_64.exe" } else { "Kaleido-linux-x86_64.AppImage" };

const DOCUMENTS: [(&str, &str, &str); 5] = [
    ("Privacy", include_str!("../../../../legal/privacy.en.md"), include_str!("../../../../legal/privacy.es.md")),
    ("Security", include_str!("../../../../legal/security.en.md"), include_str!("../../../../legal/security.es.md")),
    ("Terms", include_str!("../../../../legal/terms.en.md"), include_str!("../../../../legal/terms.es.md")),
    ("Kaleido license", include_str!("../../../../LICENSE"), include_str!("../../../../LICENSE")),
    ("Open-source licenses", include_str!("../../../../legal/third-party.txt"), include_str!("../../../../legal/third-party.txt")),
];

/// Where the search for a new version is.
#[derive(Debug, Clone, Default, PartialEq)]
enum Stage {
    #[default]
    Idle,
    Checking,
    Current,
    Available(Release),
}

/// New versions, and what only this window knows.
#[derive(Default)]
pub struct Updates {
    stage: Stage,
    problem: Option<String>,
    last_look: Option<Timestamp>,
    login_problem: Option<String>,
    opens_at_login: bool,
    open_apps: Vec<AppRule>,
    is_wrong_channel: bool,
}

impl App {
    /// Opens the settings, on a page when one is asked for.
    pub fn show_settings(self: &Rc<Self>, page: Option<SettingsPage>) {
        if self.settings.borrow().is_none() {
            match SettingsWindow::new() {
                Ok(window) => {
                    self.speak(|| {});
                    self.connect_settings(&window);
                    *self.settings.borrow_mut() = Some(window);
                }
                Err(error) => return eprintln!("Kaleido could not open its settings: {error}"),
            }
            self.write_fields();
            self.read_system();
        }
        let Some(window) = self.settings.borrow().as_ref().map(SettingsWindow::clone_strong) else { return };
        if let Some(page) = page {
            window.global::<SettingsState>().set_page(page);
        }
        self.refresh();
        if !self.system.pretends && let Err(error) = window.show() {
            eprintln!("Kaleido could not show its settings: {error}");
        }
    }

    /// The settings window, for pictures.
    pub fn settings_window(&self) -> Option<SettingsWindow> {
        self.settings.borrow().as_ref().map(SettingsWindow::clone_strong)
    }

    fn connect_settings(self: &Rc<Self>, window: &SettingsWindow) {
        draw_shapes(window, !prefers_no_motion());
        let agents = window.global::<AgentState>();
        when!(self, agents.on_connected, |app, id| app.window.global::<AgentState>().invoke_connected(id));
        let state = window.global::<SettingsState>();
        let weak = window.as_weak();
        self.connect_voice(&state);
        self.connect_choices(&state, move || weak.upgrade().map(|window| window.global::<SettingsState>().get_name()));
        let weak = window.as_weak();
        let field = move |read: fn(&SettingsState) -> slint::SharedString| weak.upgrade().map(|window| read(&window.global::<SettingsState>())).unwrap_or_default();
        when!(self, state.on_language_picked, |app, index| app.pick_language(index));
        when!(self, state.on_theme_picked, |app, index| { app.prefer(|settings| settings.theme = Theme::ALL[index as usize]); app.refresh() });
        when!(self, state.on_provider_picked, |app, index| app.choose_brain(|brain| brain.provider = PROVIDERS[index as usize]));
        when!(self, state.on_claude_picked, |app, index| app.choose_brain(|brain| brain.claude_model = CLAUDE_MODELS[index as usize].0.into()));
        let read = field.clone();
        when!(self, state.on_address_changed, |app| app.choose_brain(|brain| brain.address = read(|state| state.get_address()).trim().into()));
        when!(self, state.on_server_picked, |app, index| { app.choose_brain(|brain| brain.address = SERVERS[index as usize].into()); app.write_fields() });
        let read = field.clone();
        when!(self, state.on_key_saved, |app| {
            let key = read(|state| state.get_key()).trim().to_owned();
            if !key.is_empty() {
                app.write_fields();
                app.try_brain(Some(key));
            }
        });
        when!(self, state.on_key_removed, |app| app.remove_key());
        when!(self, state.on_model_picked, |app, index| { let model = app.brain.borrow().models.get(index as usize).cloned(); model.map(|model| app.choose_brain(|brain| brain.compatible_model = model)) });
        let read = field.clone();
        when!(self, state.on_model_typed, |app| app.choose_brain(|brain| brain.compatible_model = read(|state| state.get_typed_model()).trim().into()));
        when!(self, state.on_checked, |app| app.try_brain(None));
        when!(self, state.on_day_toggled, |app, day| { app.prefer(|settings| toggle(&mut settings.work_hours.weekdays, day as u8)); app.refresh() });
        when!(self, state.on_start_changed, |app, minute| { app.prefer(|settings| settings.work_hours.start_minute = minute as u16); app.refresh() });
        when!(self, state.on_end_changed, |app, minute| { app.prefer(|settings| settings.work_hours.end_minute = minute as u16); app.refresh() });
        when!(self, state.on_idle_picked, |app, index| { app.prefer(|settings| settings.presence_idle_seconds = IDLES[index as usize]); app.refresh() });
        when!(self, state.on_rule_added, |app, index| {
            let rule = app.updates.borrow().open_apps.get(index as usize).cloned();
            if let Some(rule) = rule { app.prefer(|settings| settings.app_rules.push(rule)) }
            app.read_system();
            app.refresh()
        });
        when!(self, state.on_rule_removed, |app, id| { app.prefer(|settings| settings.app_rules.retain(|rule| rule.app_id != id.as_str())); app.read_system(); app.refresh() });
        when!(self, state.on_extend_picked, |app, index| { app.prefer(|settings| settings.extend_minutes = EXTENDS[index as usize]); app.refresh() });
        when!(self, state.on_length_toggled, |app, index| {
            let minutes = LENGTHS[index as usize];
            app.prefer(|settings| if settings.span_minutes.contains(&minutes) || settings.span_minutes.len() < MOST_LENGTHS { toggle(&mut settings.span_minutes, minutes) });
            app.refresh()
        });
        let read = field.clone();
        when!(self, state.on_discord_changed, |app| { app.prefer(|settings| settings.discord_app_id = call_app_id(&read(|state| state.get_discord_id()))); app.refresh() });
        when!(self, state.on_discord_connected, |app| app.connect_discord(true));
        when!(self, state.on_discord_left, |app| app.leave_discord());
        let read = field.clone();
        when!(self, state.on_obs_connected, |app| {
            let (port, password) = (read(|state| state.get_port()).trim().parse().ok(), read(|state| state.get_password()).into());
            app.write_fields();
            app.follow_obs(port, password)
        });
        when!(self, state.on_obs_left, |app| app.leave_obs());
        let read = field.clone();
        when!(self, state.on_channel_saved, |app| {
            let is_channel = app.use_channel(&read(|state| state.get_channel()));
            app.updates.borrow_mut().is_wrong_channel = !is_channel;
            if is_channel { let _ = app.show_chat(true); }
            app.refresh()
        });
        when!(self, state.on_channel_disconnected, |app| { let _ = app.show_chat(false); });
        when!(self, state.on_town_searched, |app| app.find_town(&field(|state| state.get_town())));
        when!(self, state.on_town_picked, |app, index| {
            let town = match &app.weather.borrow().search { Search::Found(towns) => towns.get(index as usize).cloned(), _ => None };
            town.map(|town| app.live_in(Some(town)))
        });
        when!(self, state.on_town_removed, |app| app.live_in(None));
        when!(self, state.on_update_acted, |app| app.act_on_update());
        when!(self, state.on_document_opened, |app, index| app.read_document(index as usize));
        when!(self, state.on_link_opened, |app, address| app.open(&address));
        when!(self, state.on_supported, |app| app.open(SUPPORT));
    }

    /// The choices the welcome shares with the settings.
    pub(super) fn connect_choices(self: &Rc<Self>, state: &SettingsState, name: impl Fn() -> Option<slint::SharedString> + 'static) {
        when!(self, state.on_named, |app| {
            let name = name().unwrap_or_default().trim().to_owned();
            app.prefer(|settings| settings.name = name);
            app.refresh()
        });
        when!(self, state.on_flipped, |app, flag| app.flip(flag));
        when!(self, state.on_module_toggled, |app, id| { app.prefer(|settings| toggle_module(&mut settings.modules, MODULES[id as usize])); app.refresh() });
    }

    fn flip(self: &Rc<Self>, flag: Flag) {
        match flag {
            Flag::Login => return self.set_login(),
            Flag::Clips => { let on = !self.engine.borrow().settings().keeps_clips; return self.keep_clips(on) }
            _ => {}
        }
        self.prefer(|settings| {
            let choice = match flag {
                Flag::AwakeKey => &mut settings.awake_shortcut,
                Flag::MicrophoneKey => &mut settings.microphone_shortcut,
                Flag::Brief => &mut settings.daily_brief,
                Flag::Sounds => &mut settings.sounds,
                Flag::Downloads => &mut settings.shows_downloads,
                Flag::Hours => &mut settings.work_hours_enabled,
                Flag::Presence => &mut settings.presence_enabled,
                Flag::AppRules => &mut settings.app_rules_enabled,
                Flag::Display => &mut settings.keep_display_awake,
                Flag::AgentsAwake => &mut settings.agents_keep_awake,
                Flag::Voice => &mut settings.speech.enabled,
                Flag::Updates | Flag::Login | Flag::Clips => &mut settings.checks_updates,
            };
            *choice = !*choice;
        });
        self.refresh();
    }

    fn set_login(self: &Rc<Self>) {
        let (machine, on) = (self.system.machine.clone(), !self.updates.borrow().opens_at_login);
        self.aside(move || (machine.set_opens_at_login(on), machine.opens_at_login()), |app, (result, is_on)| {
            let problem = result.err().map(|refusal| app.explain(&refusal));
            let mut part = app.updates.borrow_mut();
            (part.login_problem, part.opens_at_login) = (problem, is_on);
            drop(part);
            app.refresh();
        });
    }

    /// Asks the system for what the window shows about it.
    fn read_system(self: &Rc<Self>) {
        let (machine, apps) = (self.system.machine.clone(), self.system.apps.clone());
        self.aside(move || (machine.opens_at_login(), apps.open()), |app, (opens_at_login, open)| {
            let taken: Vec<_> = app.engine.borrow().settings().app_rules.iter().map(|rule| rule.app_id.clone()).collect();
            let mut part = app.updates.borrow_mut();
            part.opens_at_login = opens_at_login;
            part.open_apps = open.into_iter().filter(|app| !taken.contains(&app.id)).map(|app| AppRule { app_id: app.id, name: app.name }).collect();
            drop(part);
            app.refresh();
        });
    }

    fn pick_language(self: &Rc<Self>, index: i32) {
        let chosen = usize::try_from(index - 1).ok().map(|index| NAMES[index].0.to_owned());
        self.choices.borrow_mut().language = chosen;
        self.save_choices();
        self.speak_language();
        self.write_fields();
        self.refresh();
    }

    /// Reads and writes everything in the language of the user, now.
    pub(super) fn speak_language(&self) {
        let language = self.choices.borrow().language.clone();
        *self.words.borrow_mut() = Rc::new(Words::new(language.as_deref().unwrap_or(&self.locale)));
        // The region still decides how hours and degrees look.
        let same = language.as_ref().is_none_or(|language| self.locale.starts_with(language.split('-').next().unwrap_or(language)));
        *self.calendar.borrow_mut() = Rc::new(crate::calendar::Calendar::new(if same { &self.locale } else { language.as_deref().unwrap_or_default() }));
        self.speak(|| {});
        self.window.global::<crate::ui::AssistantState>().set_credit(self.credit());
        self.retell_assistant();
    }

    /// Translates the windows that exist.
    pub(super) fn speak(&self, then: impl FnOnce()) {
        let code = self.words().code();
        if slint::select_bundled_translation(code).is_err() {
            let _ = slint::select_bundled_translation("");
        }
        then();
    }

    /// Writes the fields of the user again: they are only read while they are edited.
    pub(super) fn write_fields(&self) {
        let settings = self.engine.borrow().settings().clone();
        let write = |state: &SettingsState| {
            state.set_name(settings.name.as_str().into());
            state.set_address(settings.brain.address.as_str().into());
            state.set_typed_model(settings.brain.compatible_model.as_str().into());
            state.set_key("".into());
            state.set_password("".into());
            state.set_discord_id(settings.discord_app_id.as_str().into());
            state.set_port(settings.studio_port.to_string().into());
            state.set_channel(settings.chat_channel.as_str().into());
            state.set_town("".into());
        };
        if let Some(window) = &*self.settings.borrow() {
            write(&window.global::<SettingsState>());
        }
        if let Some(window) = &*self.welcome.borrow() {
            write(&window.global::<SettingsState>());
        }
    }

    pub(super) fn show_settings_state(&self) {
        self.show_weather_card();
        if let Some(window) = &*self.settings.borrow() {
            self.write_settings(&window.global::<SettingsState>());
        }
        if let Some(window) = &*self.welcome.borrow() {
            self.write_settings(&window.global::<SettingsState>());
        }
    }

    fn write_settings(&self, state: &SettingsState) {
        let (words, calendar, engine) = (self.words(), self.calendar(), self.engine.borrow());
        let settings = engine.settings();
        let part = self.updates.borrow();
        fill!(state, get_languages, set_languages, [words.say("The one of this computer")].into_iter().chain(NAMES.map(|(_, name)| name.into())).map(Into::into).collect());
        let language = self.choices.borrow().language.clone();
        state.set_language(language.and_then(|language| NAMES.iter().position(|(code, _)| *code == language)).map_or(0, |index| index as i32 + 1));
        state.set_opens_at_login(part.opens_at_login);
        state.set_awake_key(settings.awake_shortcut);
        state.set_microphone_key(settings.microphone_shortcut);
        state.set_brief(settings.daily_brief);
        state.set_clips(settings.keeps_clips);
        state.set_sounds(settings.sounds);
        fill!(state, get_themes, set_themes, Theme::ALL.map(tint).into());
        fill!(state, get_theme_names, set_theme_names, Theme::ALL.map(|theme| words.say(theme_name(theme)).into()).into());
        state.set_theme(Theme::ALL.iter().position(|theme| *theme == settings.theme).unwrap_or(0) as i32);
        fill!(state, get_modules, set_modules, MODULES.iter().enumerate().map(|(id, module)| {
            let (title, glyph, tint) = piece(*module);
            ModuleRow { id: id as i32, title: words.say(title).into(), glyph, tint, is_on: settings.modules.contains(module) }
        }).collect());
        state.set_downloads(settings.shows_downloads);
        self.write_brain(state);
        self.write_voice(state, &words);
        state.set_hours_on(settings.work_hours_enabled);
        fill!(state, get_days, set_days, calendar.week().map(|day| WorkDay { id: day.into(), letter: calendar.letter(weekday(day)).into(), name: calendar.weekday(weekday(day)).into(), is_on: settings.work_hours.weekdays.contains(&day) }).into());
        state.set_start_minute(settings.work_hours.start_minute.into());
        state.set_end_minute(settings.work_hours.end_minute.into());
        state.set_start(calendar.minute(settings.work_hours.start_minute).into());
        state.set_end(calendar.minute(settings.work_hours.end_minute).into());
        state.set_can_nudge(self.system.machine.can_nudge());
        state.set_presence(settings.presence_enabled);
        fill!(state, get_idles, set_idles, IDLES.map(|seconds| if seconds < 60 { format!("{seconds} s") } else { length(seconds / 60) }.into()).into());
        state.set_idle(position(&IDLES, settings.presence_idle_seconds));
        state.set_app_rules_on(settings.app_rules_enabled);
        fill!(state, get_rules, set_rules, settings.app_rules.iter().map(|rule| RuleRow { id: rule.app_id.as_str().into(), name: rule.name.as_str().into() }).collect());
        fill!(state, get_open_apps, set_open_apps, part.open_apps.iter().map(|app| app.name.as_str().into()).collect());
        state.set_display(settings.keep_display_awake);
        fill!(state, get_extends, set_extends, EXTENDS.map(|minutes| length(minutes).into()).into());
        state.set_extend(position(&EXTENDS, settings.extend_minutes));
        fill!(state, get_lengths, set_lengths, LENGTHS.map(|minutes| length(minutes).into()).into());
        fill!(state, get_length_marks, set_length_marks, LENGTHS.map(|minutes| settings.span_minutes.contains(&minutes)).into());
        let mut shown = settings.span_minutes.clone();
        shown.sort_unstable();
        state.set_shown_lengths(shown.into_iter().map(length).collect::<Vec<_>>().join(", ").into());
        state.set_agents_awake(settings.agents_keep_awake);
        state.set_has_agents(self.has_agents());
        self.write_connections(state);
        self.write_updates(state, &part, &words);
        state.set_updates(settings.checks_updates);
        state.set_problem(match state.get_page() {
            SettingsPage::General => part.login_problem.clone(),
            SettingsPage::About => part.problem.clone(),
            _ => None,
        }.unwrap_or_default().into());
    }

    fn write_brain(&self, state: &SettingsState) {
        let settings = self.engine.borrow().settings().brain.clone();
        let part = self.brain.borrow();
        state.set_provider(match settings.provider {
            BrainProvider::Off | BrainProvider::OnDevice => Provider::Off,
            BrainProvider::ClaudeCode => Provider::ClaudeCode,
            BrainProvider::Claude => Provider::Claude,
            BrainProvider::Compatible => Provider::Compatible,
        });
        fill!(state, get_claude_models, set_claude_models, CLAUDE_MODELS.map(|(_, name)| name.into()).into());
        state.set_claude_model(CLAUDE_MODELS.iter().position(|(id, _)| *id == settings.claude_model).unwrap_or(0) as i32);
        state.set_host(settings.host().unwrap_or_default().into());
        state.set_is_local(settings.is_local());
        state.set_has_key(part.has_key);
        fill!(state, get_models, set_models, part.models.iter().map(|model| model.as_str().into()).collect());
        state.set_model(part.models.iter().position(|model| *model == settings.compatible_model).map_or(-1, |index| index as i32));
        let (check, reason) = match &part.trial {
            Trial::None => (Check::None, ""),
            Trial::Running => (Check::Running, ""),
            Trial::Works => (Check::Works, ""),
            Trial::Failed(reason) => (Check::Failed, reason.as_str()),
        };
        state.set_check(check);
        state.set_check_reason(reason.into());
        state.set_can_check(part.has_key || settings.is_local() || settings.provider == BrainProvider::ClaudeCode);
    }

    fn write_connections(&self, state: &SettingsState) {
        let (settings, words, part) = (self.engine.borrow().settings().clone(), self.words(), self.connections.borrow());
        let link = |state| match state {
            LinkState::Off => Link::Off,
            LinkState::Connecting => Link::Connecting,
            LinkState::On => Link::On,
            LinkState::Failed => Link::Failed,
        };
        state.set_discord(link(part.discord.state()));
        state.set_discord_problem(part.discord.problem().into());
        state.set_discord_allowed(part.is_allowed);
        state.set_obs(link(part.obs.state()));
        state.set_obs_problem(part.obs.problem().into());
        state.set_kept_channel(settings.chat_channel.as_str().into());
        state.set_chat_open(self.engine.borrow().is_chat_open());
        state.set_twitch(link(part.twitch.state()));
        state.set_twitch_problem(part.twitch.problem().into());
        state.set_is_wrong_channel(self.updates.borrow().is_wrong_channel);
        state.set_kept_town(settings.town.map(|town| town.name).unwrap_or_default().into());
        let search = &self.weather.borrow().search;
        state.set_is_searching(*search == Search::Searching);
        state.set_town_problem(match search {
            Search::Missing => words.say("No town has that name."),
            Search::Failed => words.say("Maps did not answer. Try again in a while."),
            _ => String::new(),
        }.into());
        fill!(state, get_towns, set_towns, match search { Search::Found(towns) => towns.iter().map(|town| town.name.as_str().into()).collect(), _ => Vec::new() });
    }

    fn write_updates(&self, state: &SettingsState, part: &Updates, words: &Words) {
        state.set_version(env!("CARGO_PKG_VERSION").into());
        let (stage, text, label) = match &part.stage {
            Stage::Idle => (UpdateStage::Idle, String::new(), words.say("Check for Updates")),
            Stage::Checking => (UpdateStage::Checking, words.say("Looking for a new version…"), words.say("Check for Updates")),
            Stage::Current => (UpdateStage::Current, words.say("This is the newest version."), words.say("Check for Updates")),
            Stage::Available(release) => (
                UpdateStage::Available,
                words.fill("Kaleido %@ is ready to download.", &[&release.version]),
                words.fill("Update (%@)", &[&crate::platform::load::bytes(release.size)]),
            ),
        };
        state.set_stage(stage);
        state.set_stage_text(text.into());
        state.set_update_label(label.into());
    }

    pub(super) fn tick_updates(self: &Rc<Self>) {
        let part = self.updates.borrow();
        let is_due = !self.system.pretends && self.engine.borrow().settings().checks_updates && matches!(part.stage, Stage::Idle | Stage::Current) && is_look_due(part.last_look, Timestamp::now());
        drop(part);
        if is_due {
            self.look_for_update(true);
        }
    }

    /// Nothing is replaced from here: the page of the release has the file, and the user installs it.
    fn act_on_update(self: &Rc<Self>) {
        let stage = self.updates.borrow().stage.clone();
        match stage {
            Stage::Checking => {}
            Stage::Available(_) => { self.open(RELEASES); }
            Stage::Idle | Stage::Current => self.look_for_update(false),
        }
    }

    fn look_for_update(self: &Rc<Self>, is_silent: bool) {
        {
            let mut part = self.updates.borrow_mut();
            part.last_look = Some(Timestamp::now());
            if !is_silent {
                (part.stage, part.problem) = (Stage::Checking, None);
            }
        }
        self.later(async { GithubReleases::default().newer(env!("CARGO_PKG_VERSION"), PACKAGE).await }, move |app, found| {
            let mut part = app.updates.borrow_mut();
            match found {
                Ok(release) => part.stage = release.map_or(Stage::Current, Stage::Available),
                Err(_) if is_silent => {}
                Err(error) => {
                    let text = if error == UpdateError::Busy { "GitHub asks to wait. Try again in an hour." } else { "GitHub could not be reached. Check your connection and try again." };
                    (part.stage, part.problem) = (Stage::Idle, Some(app.words().say(text)));
                }
            }
            drop(part);
            app.refresh();
        });
        self.refresh();
    }

    fn read_document(&self, index: usize) {
        let (title, english, spanish) = DOCUMENTS[index];
        let words = self.words();
        let text = if words.code() == "es" { spanish } else { english };
        if let Some(window) = &*self.settings.borrow() {
            let state = window.global::<SettingsState>();
            state.set_document_title(words.say(title).into());
            state.set_document(list(paragraphs(text, title.contains("icense"))));
            state.set_page(SettingsPage::Document);
        }
    }
}

/// One text per paragraph. Licenses are plain text, so nothing in them is read as markup.
fn paragraphs(text: &str, is_plain: bool) -> Vec<slint::StyledText> {
    if is_plain {
        return text.split("\n\n").map(slint::StyledText::from_plain_text).collect();
    }
    let line = |line: &str| match line.trim_start_matches('#') {
        title if title.len() < line.len() => super::assistant::styled(&format!("**{}**", title.trim())),
        _ => super::assistant::styled(&line.strip_prefix("- ").map_or_else(|| line.to_owned(), |item| format!("• {item}"))),
    };
    text.lines().filter(|text| !text.trim().is_empty()).map(line).collect()
}

fn theme_name(theme: Theme) -> &'static str {
    match theme {
        Theme::Black => "Black",
        Theme::Graphite => "Graphite",
        Theme::Dusk => "Dusk",
        Theme::Ocean => "Ocean",
        Theme::Forest => "Forest",
        Theme::Orchid => "Orchid",
    }
}

fn position(choices: &[u32], chosen: u32) -> i32 {
    choices.iter().position(|choice| *choice == chosen).map_or(-1, |index| index as i32)
}

fn toggle<T: Ord + Copy>(kept: &mut Vec<T>, one: T) {
    match kept.iter().position(|known| *known == one) {
        Some(index) => { kept.remove(index); }
        None => kept.push(one),
    }
    kept.sort_unstable();
}

/// Pieces keep the order of the island.
fn toggle_module(kept: &mut Vec<Module>, one: Module) {
    let was_kept = kept.contains(&one);
    *kept = MODULES.into_iter().filter(|module| if *module == one { !was_kept } else { kept.contains(module) }).collect();
}
