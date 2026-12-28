//! One request at a time: carries out what the core asks for and shows how it went.
use super::{App, fill, list, when};
use crate::{features::{ABILITIES, Ability, NOT_YET, address, can_do, proposal}, platform::{files, load}, ports::{Named, PlayerOrder, Refusal}, ui::{self, AgentOffer, AssistantState, BarItem, CardKind, ClipRow, DrawnPiece, FileRow, Idea, ListItem, MusicPanel, TableRow}, words::Words};
use kaleido_application::{AppOption, AssistantEffect, AssistantEvent, Outcome};
use kaleido_domain::{AppMatch, AppRole, Command, Page, Piece, SearchPlace, StudioAction, SystemTool, count_taste, draw, match_app};
use slint::{ComponentHandle, StyledText};
use std::{cell::{Cell, RefCell}, path::Path, rc::Rc, time::Duration};

const SHOWN_IDEAS: usize = 3;
const LONGEST_CLIP: usize = 30;

/// What the page remembers between requests.
#[derive(Default)]
pub struct Part {
    ideas: RefCell<Vec<Idea>>,
    drawn: RefCell<Option<String>>,
    copied: Cell<Option<u64>>,
}

impl App {
    pub(super) fn connect_assistant(self: &Rc<Self>) {
        let state = self.window.global::<AssistantState>();
        when!(self, state.on_edited, |app| { let text = app.input(); app.tell(AssistantEvent::Edited { text }) });
        when!(self, state.on_returned, |app| { let (text, mind) = (app.input(), app.mind()); app.tell(AssistantEvent::Returned { text, mind }) });
        when!(self, state.on_sent, |app| { let text = app.input(); app.ask(&text) });
        when!(self, state.on_confirmed, |app| app.tell(AssistantEvent::Confirmed));
        when!(self, state.on_cancelled, |app| app.tell(AssistantEvent::Cancelled));
        when!(self, state.on_chosen, |app, example| app.write(&example));
        when!(self, state.on_helped, |app| { let question = app.words().say("What can you do?"); app.ask(&question) });
        when!(self, state.on_said, |app, text| app.ask(&text));
        when!(self, state.on_copied, |app| { let answer = app.engine.borrow().assistant().answer.clone(); answer.map(|answer| app.copy(answer)) });
        when!(self, state.on_set_up, |app| app.show_settings(Some(ui::SettingsPage::Assistant)));
        when!(self, state.on_asked, |app, id| app.ask_agent(id));
        when!(self, state.on_clips_allowed, |app| app.keep_clips(true));
        when!(self, state.on_clip_copied, |app, id| app.copy_clip(id as u64));
        when!(self, state.on_clip_forgotten, |app, id| { app.engine.borrow_mut().forget_clip(id as u64); app.refresh() });
        when!(self, state.on_clips_cleared, |app| { app.engine.borrow_mut().clear_clips(); app.refresh() });
        when!(self, state.on_app_chosen, |app, index| { let name = app.engine.borrow().assistant().choices.get(index as usize).map(|choice| choice.name.clone()); name.map(|name| app.tell(AssistantEvent::Chose { name })) });
        when!(self, state.on_file_opened, |app, path| app.open(&path));
        when!(self, state.on_file_shown, |app, path| { let folder = Path::new(path.as_str()).parent().map(|folder| folder.display().to_string()); folder.map(|folder| app.open(&folder)) });
        when!(self, state.on_credited, |app, address| app.open(&address));
        self.shuffle_ideas();
    }

    fn input(&self) -> String {
        self.window.global::<AssistantState>().get_input().into()
    }

    /// Asks for something, as if the user had written it.
    pub fn ask(self: &Rc<Self>, text: &str) {
        self.window.global::<AssistantState>().set_input(text.into());
        self.tell(AssistantEvent::Submitted { text: text.into(), by_voice: self.has_voice(), mind: self.mind() });
    }

    /// Writes an example without sending it.
    fn write(self: &Rc<Self>, example: &str) {
        self.tell(AssistantEvent::Cancelled);
        self.window.global::<AssistantState>().set_input(example.into());
        self.refresh();
        self.focus_field();
    }

    /// Tells the core what happened and does what it asks for.
    pub fn tell(self: &Rc<Self>, event: AssistantEvent) {
        self.step(event);
        let is_impossible = !self.system.pretends && self.engine.borrow().assistant().pending.as_ref().is_some_and(|command| !can_do(command));
        if is_impossible {
            self.step(AssistantEvent::Cancelled);
            self.step(AssistantEvent::Reported { outcome: self.not_yet() });
        }
        self.refresh();
    }

    fn step(self: &Rc<Self>, event: AssistantEvent) {
        let effects = self.engine.borrow_mut().assist(event);
        for effect in effects {
            self.carry_out(effect);
        }
    }

    fn carry_out(self: &Rc<Self>, effect: AssistantEffect) {
        match effect {
            AssistantEffect::ClearInput => self.window.global::<AssistantState>().set_input("".into()),
            AssistantEffect::ReadCopied { question } => {
                let clipboard = self.system.clipboard.clone();
                self.aside(move || clipboard.read(), move |app, copied| app.tell(AssistantEvent::CopiedRead { question, text: copied.map(|copied| copied.text) }));
            }
            // No model of this computer is known yet, so nothing is reasoned here.
            AssistantEffect::Reason { attempt, .. } => self.step(AssistantEvent::Reasoned { attempt, verdict: None }),
            AssistantEffect::Ask { attempt, question } => self.consult(attempt, question),
            AssistantEffect::Perform { command, .. } => self.perform(command),
            AssistantEffect::Hush => { self.hush(); }
            AssistantEffect::Say { text, by_voice, is_whole } => self.say_answer(text, by_voice, is_whole),
            AssistantEffect::SayFeedback => {
                let text = self.engine.borrow().assistant().feedback.as_ref().map(|outcome| self.words().outcome(outcome)).unwrap_or_default();
                self.say_answer(text, true, false);
            }
            AssistantEffect::Refresh => {}
        }
    }

    pub(super) fn done(self: &Rc<Self>, outcome: Outcome) {
        self.tell(AssistantEvent::Performed { outcome });
    }

    /// Ends a request that either worked or has a problem to tell.
    pub(super) fn ended(self: &Rc<Self>, problem: Option<String>) {
        self.done(problem.map_or(Outcome::Done, |text| Outcome::Problem { text }));
    }

    fn not_yet(&self) -> Outcome {
        Outcome::Problem { text: self.words().say(NOT_YET) }
    }

    /// Why the system did not do something, in words.
    pub(super) fn explain(&self, refusal: &Refusal) -> String {
        self.words().say(match refusal {
            Refusal::Unsupported => NOT_YET,
            Refusal::NoPlayer => "Open a player first.",
            Refusal::Failed => "This computer could not do that.",
        })
    }

    /// Runs an order to the system and ends the request with its result.
    fn try_to(self: &Rc<Self>, order: impl FnOnce() -> Result<Outcome, Refusal> + Send + 'static) {
        self.aside(order, |app, result| {
            let outcome = result.unwrap_or_else(|refusal| Outcome::Problem { text: app.explain(&refusal) });
            app.done(outcome);
        });
    }

    fn perform(self: &Rc<Self>, command: Command) {
        let words = self.words();
        if let Some(address) = address(&command) {
            return if self.open(&address) { self.done(Outcome::Done) } else { self.done(Outcome::Problem { text: words.say("Open a browser first.") }) };
        }
        match command {
            Command::CreateReminder { .. } if self.system.pretends => self.done(Outcome::ReminderSaved),
            Command::CreateEvent { .. } if self.system.pretends => self.done(Outcome::EventAdded),
            Command::Music { action, service } => {
                let player = self.system.player.clone();
                self.try_to(move || player.send(PlayerOrder::Do(action), service).map(|()| Outcome::Done));
            }
            Command::NameSong => {
                let song = self.music.borrow().song();
                self.done(song.map_or_else(|| Outcome::Problem { text: words.say("Nothing playing") }, |text| Outcome::Told { text }));
            }
            Command::PlayMusic { query, service } => self.play_named(&query, service),
            Command::Call { action } => self.act_on_call(action, |app, problem| app.ended(problem)),
            Command::Studio { action } => self.act_on_studio(action, |app, problem| app.ended(problem)),
            Command::ShowLyrics if self.music.borrow().media().is_none() => self.done(Outcome::Problem { text: words.say("Nothing playing") }),
            Command::ShowLyrics => { self.show_panel(MusicPanel::Lyrics); self.done(Outcome::Quiet) }
            Command::ShowMixer => { self.show_panel(MusicPanel::Mixer); self.done(Outcome::Quiet) }
            Command::SetAppVolume { name, change } => self.change_app_volume(name, change),
            Command::ShowChat { on } => { let problem = self.show_chat(on); self.done(problem.map_or(Outcome::Quiet, |text| Outcome::Problem { text })) }
            Command::ShowControls => { self.show_page(Page::Mac); self.done(Outcome::Quiet) }
            Command::ShowDesktop => { self.show_settings(Some(ui::SettingsPage::Appearance)); self.done(Outcome::Quiet) }
            Command::ShowDay => { self.show_page(Page::Day); self.done(Outcome::DayShown) }
            Command::ShowWeather => self.tell_weather(),
            Command::Count { from, to } => self.count(from, to),
            Command::System { tool } => self.use_tool(tool),
            Command::CreateReminder { .. } | Command::CreateEvent { .. } | Command::Browser { .. } | Command::SetWidget { .. } => { let outcome = self.not_yet(); self.done(outcome) }
            _ => self.done(Outcome::Quiet),
        }
    }

    /// Counts out loud when there is a voice, and in writing otherwise.
    fn count(self: &Rc<Self>, from: u32, to: u32) {
        let text = counted(from, to, &self.words());
        if count_taste(from, to).is_some() {
            self.step(AssistantEvent::Counted { text: text.clone() });
            self.say_answer(text, true, true);
        } else {
            let numbers: Vec<_> = if from <= to { (from..=to).collect() } else { (to..=from).rev().collect() };
            let shown = numbers.clone();
            self.count_aloud(numbers, move |app, index| app.tell(AssistantEvent::Counted { text: shown[index].to_string() }), move |app| app.tell(AssistantEvent::Counted { text }));
        }
        self.done(Outcome::Quiet);
    }

    fn use_tool(self: &Rc<Self>, tool: SystemTool) {
        let words = self.words();
        let (sound, machine) = (self.system.sound.clone(), self.system.machine.clone());
        let outcome = Outcome::of(&tool);
        match tool {
            SystemTool::OpenApp { name, role } => {
                let apps = self.system.apps.clone();
                self.try_to(move || { let known = apps.installed(); choose(&name, role, &known, |id| apps.launch(id)) });
            }
            SystemTool::QuitApp { name, role } => {
                let apps = self.system.apps.clone();
                self.try_to(move || { let known = apps.open(); choose(&name, role, &known, |id| apps.quit(id)) });
            }
            SystemTool::Search { place: SearchPlace::Files, query } => {
                let home = self.system.home.clone();
                self.aside(move || files::find(&home, &query), |app, paths| app.done(if paths.is_empty() { Outcome::NoFiles } else { Outcome::Files { paths } }));
            }
            SystemTool::SetVolume { percent } => self.try_to(move || sound.set_level(f64::from(percent) / 100.0).map(|()| outcome)),
            SystemTool::ChangeVolume { points } => self.try_to(move || {
                let now = sound.loudness().ok_or(Refusal::Unsupported)?;
                sound.set_level((now.level + f64::from(points) / 100.0).clamp(0.0, 1.0)).map(|()| outcome)
            }),
            SystemTool::Mute { on } => self.try_to(move || sound.mute(on).map(|()| outcome)),
            SystemTool::MuteMicrophone { on } => self.try_to(move || sound.mute_microphone(on).map(|()| outcome)),
            SystemTool::SetAppearance { look } => self.try_to(move || machine.set_look(look).map(|()| outcome)),
            SystemTool::SetWifi { on } => self.try_to(move || machine.set_wifi(on).map(|()| outcome)),
            SystemTool::OpenBluetooth => self.try_to(move || machine.open_bluetooth().map(|()| outcome)),
            SystemTool::SleepDisplay => self.try_to(move || machine.sleep_display().map(|()| outcome)),
            SystemTool::Screenshot => self.try_to(move || machine.screenshot().map(|()| outcome)),
            SystemTool::RecordScreen { on: false } if self.connections.borrow().studio().is_recording => self.act_on_studio(StudioAction::StopRecording, |app, problem| app.ended(problem)),
            SystemTool::RecordScreen { on: false } => self.done(Outcome::Problem { text: words.say("Nothing is being recorded.") }),
            SystemTool::Battery => self.aside(move || machine.battery(), |app, battery| {
                let words = app.words();
                let text = match battery {
                    Some(battery) => words.fill(if battery.is_charging { "Battery at %lld%%, charging." } else { "Battery at %lld%%." }, &[&battery.percent.to_string()]),
                    None => words.say("This computer has no battery."),
                };
                app.done(Outcome::Told { text });
            }),
            SystemTool::Storage => {
                let home = self.system.home.clone();
                self.aside(move || load::storage(&home), |app, storage| {
                    let outcome = storage.map(|(free, total)| Outcome::Told { text: app.words().fill("%@ free of %@.", &[&load::bytes(free), &load::bytes(total)]) });
                    app.done(outcome.unwrap_or_else(|| Outcome::Problem { text: app.explain(&Refusal::Failed) }));
                });
            }
            SystemTool::Load => self.aside(load::read, |app, now| {
                let text = app.words().fill("Processor at %@. Memory: %@ of %@.", &[&format!("{:.0}%", now.processor), &load::bytes(now.used), &load::bytes(now.total)]);
                app.done(Outcome::Told { text });
            }),
            _ => { let outcome = self.not_yet(); self.done(outcome) }
        }
    }

    /// Opens an address, a file or a folder the way the user has chosen.
    pub(super) fn open(&self, target: &str) -> bool {
        self.system.pretends || open::that_detached(target).is_ok()
    }

    /// Copies a text the user asked to copy.
    pub(super) fn copy(self: &Rc<Self>, text: String) {
        let clipboard = self.system.clipboard.clone();
        self.aside(move || clipboard.write(&text), |app, result| {
            if let Err(refusal) = result {
                let text = app.explain(&refusal);
                app.tell(AssistantEvent::Reported { outcome: Outcome::Problem { text } });
            }
        });
    }

    fn copy_clip(self: &Rc<Self>, id: u64) {
        let text = self.engine.borrow().clips().iter().find(|clip| clip.id == id).map(|clip| clip.text.clone());
        if let Some(text) = text {
            self.assistant.copied.set(Some(id));
            self.copy(text);
            self.refresh();
        }
    }

    /// Turns the memory of copied texts on or off. What was copied before is not looked at.
    pub(super) fn keep_clips(self: &Rc<Self>, on: bool) {
        self.strips.borrow_mut().skip_copied();
        self.prefer(|settings| settings.keeps_clips = on);
        self.refresh();
    }

    fn shuffle_ideas(&self) {
        let ready: Vec<_> = ABILITIES.iter().filter(|ability| ability.is_ready || self.system.pretends).collect();
        let turn = if self.system.pretends { 0 } else { jiff::Timestamp::now().as_millisecond() as usize };
        let words = self.words();
        // Steps that share no factor with the length never repeat one.
        let step = (1..ready.len()).filter(|step| gcd(*step, ready.len()) == 1).nth(turn % 7).unwrap_or(1);
        *self.assistant.ideas.borrow_mut() = (0..SHOWN_IDEAS).map(|index| idea(ready[(turn / 7 + index * step) % ready.len()], &words)).collect();
        let state = self.window.global::<AssistantState>();
        state.set_abilities(list(ready.into_iter().map(|ability| idea(ability, &words))));
    }

    /// Texts that were chosen in the language before.
    pub(super) fn retell_assistant(&self) {
        self.shuffle_ideas();
        self.assistant.drawn.take();
    }

    pub(super) fn show_assistant(&self) {
        let (state, words, calendar, engine) = (self.window.global::<AssistantState>(), self.words(), self.calendar(), self.engine.borrow());
        let view = engine.assistant();
        state.set_is_thinking(view.is_thinking);
        let feedback = view.feedback.as_ref();
        let shows_report = view.shows_weather && self.weather.borrow().has_report();
        state.set_is_problem(feedback.is_some_and(Outcome::is_problem));
        // The card already says it.
        state.set_feedback(feedback.filter(|outcome| !shows_report || outcome.is_problem()).map(|outcome| words.outcome(outcome)).unwrap_or_default().into());
        let card = if let Some(command) = &view.pending {
            let proposal = proposal(command, &words, &calendar);
            state.set_look(proposal.glyph);
            state.set_look_tint(proposal.tint);
            state.set_title(proposal.title.into());
            state.set_detail(proposal.detail.into());
            state.set_action(proposal.action.into());
            CardKind::Confirm
        } else if view.answer.is_some() {
            CardKind::Answer
        } else if view.shows_help {
            CardKind::Help
        } else if view.shows_clips {
            if engine.settings().keeps_clips { CardKind::Clips } else { CardKind::ClipsOff }
        } else if view.shows_weather {
            if shows_report { CardKind::Weather } else { CardKind::Empty }
        } else if !view.choices.is_empty() {
            CardKind::Choices
        } else if !view.files.is_empty() {
            CardKind::Files
        } else if view.unanswered.is_some() {
            CardKind::Unanswered
        } else if state.get_input().is_empty() && feedback.is_none() {
            CardKind::Ideas
        } else {
            CardKind::Empty
        };
        state.set_card(card);
        if *self.assistant.drawn.borrow() != view.answer {
            state.set_pieces(list(view.answer.iter().flat_map(|answer| draw(answer)).map(drawn)));
            *self.assistant.drawn.borrow_mut() = view.answer.clone();
        }
        fill!(state, get_ideas, set_ideas, self.assistant.ideas.borrow().clone());
        fill!(state, get_choices, set_choices, view.choices.iter().map(|choice| choice.name.clone().into()).collect());
        fill!(state, get_files, set_files, view.files.iter().map(|path| file(path, &self.system.home)).collect());
        fill!(state, get_clips, set_clips, engine.clips().iter().map(|clip| ClipRow {
            id: clip.id as i32,
            text: clip.text.split_whitespace().take(LONGEST_CLIP).collect::<Vec<_>>().join(" ").into(),
            time: calendar.clock(clip.at).into(),
            is_link: clip.text.starts_with("http"),
            is_copied: self.assistant.copied.get() == Some(clip.id),
        }).collect());
        fill!(state, get_offers, set_offers, self.agents.borrow().available().iter().map(|kind| AgentOffer {
            id: super::agents::number(*kind),
            glyph: super::agents::look(*kind),
            title: words.fill("Ask %@", &[kind.name()]).into(),
        }).collect());
    }

    /// Opens the question in the user's own agent.
    fn ask_agent(self: &Rc<Self>, id: i32) {
        let question = self.engine.borrow().assistant().unanswered.clone();
        if let Some(kind) = super::agents::kind(id) {
            self.launch_agent(kind, question);
        }
    }

    /// Says how something ended that nobody asked for in the text field.
    pub(super) fn report(self: &Rc<Self>, outcome: Outcome) {
        self.tell(AssistantEvent::Reported { outcome });
    }

    /// Mutes the microphone from anywhere and shows it for a moment.
    pub(super) fn switch_microphone(self: &Rc<Self>) {
        const GLANCE: Duration = Duration::from_millis(1800);
        let sound = self.system.sound.clone();
        self.aside(move || { let was_muted = sound.is_microphone_muted()?; Some(sound.mute_microphone(!was_muted).map(|()| was_muted)) }, |app, result| {
            app.report(match result {
                Some(Ok(is_on)) => Outcome::Microphone { is_on },
                Some(Err(refusal)) => Outcome::Problem { text: app.explain(&refusal) },
                None => Outcome::Problem { text: app.words().say("This microphone cannot be muted from here.") },
            });
            if app.is_present() && !app.is_open() {
                app.ask_attention(Page::Assistant);
                let weak = Rc::downgrade(app);
                slint::Timer::single_shot(GLANCE, move || { if let Some(app) = weak.upgrade() { app.relax() } });
            }
        });
    }
}

/// Finds an app by name and does something with it.
fn choose(name: &str, role: Option<AppRole>, known: &[Named], act: impl FnOnce(&str) -> Result<(), Refusal>) -> Result<Outcome, Refusal> {
    let names: Vec<_> = known.iter().map(|app| vec![app.name.clone()]).collect();
    match match_app(name, role, &names) {
        AppMatch::App { index } => act(&known[index as usize].id).map(|()| Outcome::Done),
        AppMatch::Several { indexes } => Ok(Outcome::Choices { apps: indexes.into_iter().map(|index| &known[index as usize]).map(|app| AppOption { name: app.name.clone(), path: app.id.clone() }).collect() }),
        AppMatch::Default { .. } | AppMatch::Nothing => Ok(Outcome::NotFound { name: name.into() }),
    }
}

/// Without a voice every number is written; a long count only starts.
fn counted(from: u32, to: u32, words: &Words) -> String {
    let joined = |numbers: &[u32]| numbers.iter().map(u32::to_string).collect::<Vec<_>>().join(", ");
    match count_taste(from, to) {
        Some(taste) => words.fill("Counting to %@ would take me about %@. It starts like this: %@… and so on.", &[&to.to_string(), &crate::calendar::length(taste.seconds.div_ceil(60)), &joined(&taste.numbers)]),
        None if from <= to => joined(&(from..=to).collect::<Vec<_>>()),
        None => joined(&(to..=from).rev().collect::<Vec<_>>()),
    }
}

fn idea(ability: &Ability, words: &Words) -> Idea {
    Idea { glyph: ability.glyph, tint: ability.tint, name: words.say(ability.name).into(), example: words.say(ability.example).into() }
}

fn gcd(one: usize, other: usize) -> usize {
    if other == 0 { one } else { gcd(other, one % other) }
}

fn file(path: &str, home: &Path) -> FileRow {
    let whole = Path::new(path);
    let folder = whole.parent().unwrap_or(whole);
    let short = folder.strip_prefix(home).map_or_else(|_| folder.display().to_string(), |rest| Path::new("~").join(rest).display().to_string());
    FileRow { path: path.into(), name: whole.file_name().unwrap_or_default().to_string_lossy().as_ref().into(), folder: short.into() }
}

/// Text of a model with its emphasis; plain when it is not understood.
pub(super) fn styled(markdown: &str) -> StyledText {
    StyledText::from_markdown(markdown).unwrap_or_else(|_| StyledText::from_plain_text(markdown))
}

fn drawn(piece: Piece) -> DrawnPiece {
    let empty = DrawnPiece::default();
    match piece {
        Piece::Text { markdown } => DrawnPiece { kind: ui::PieceKind::Text, text: styled(&markdown), ..empty },
        Piece::Heading { text } => DrawnPiece { kind: ui::PieceKind::Heading, text: styled(&format!("**{text}**")), ..empty },
        Piece::List { items, is_numbered } => {
            let rows = items.iter().enumerate().map(|(index, item)| ListItem { mark: if is_numbered { (index + 1).to_string().into() } else { "•".into() }, text: styled(item) });
            DrawnPiece { kind: ui::PieceKind::List, items: list(rows), ..empty }
        }
        Piece::Table { header, rows } => DrawnPiece {
            kind: ui::PieceKind::Table,
            header: list(header.into_iter().map(Into::into)),
            rows: list(rows.into_iter().map(|cells| TableRow { cells: list(cells.iter().map(|cell| styled(cell))) })),
            ..empty
        },
        Piece::Bars { bars } => {
            let most = bars.iter().map(|bar| bar.amount.abs()).fold(f64::MIN_POSITIVE, f64::max);
            let rows = bars.iter().map(|bar| BarItem { label: bar.label.clone().into(), shown: bar.shown.clone().into(), fraction: (bar.amount.abs() / most) as f32 });
            DrawnPiece { kind: ui::PieceKind::Bars, bars: list(rows), ..empty }
        }
        Piece::Choices { options } => DrawnPiece { kind: ui::PieceKind::Choices, choices: list(options.into_iter().map(Into::into)), ..empty },
    }
}
