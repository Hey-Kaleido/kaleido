//! Pictures of every view with invented data, with the names of `docs/reference/macos`.
use crate::{app::App, platform::{Store, pretend::{self, PLAYS}}, ui::{MusicPanel, SettingsPage}};
use kaleido_application::AssistantEvent;
use kaleido_domain::{AgentKind, Call, NoticeKind, Page, PieceKind, Studio, Theme};
use slint::{ComponentHandle, LogicalSize, Timer, TimerMode};
use std::{error::Error, fs, io, path::{Path, PathBuf}, rc::Rc, sync::atomic::Ordering, time::Duration};

/// The same size as the pictures of macOS.
const ISLAND: LogicalSize = LogicalSize::new(760.0, 760.0);

const DRAWINGS: [(&str, &str); 3] = [
    ("43-drawn-steps", "Para un café de prensa:\n1. Calienta el agua a **93 °C**.\n2. Pon 15 g de café molido grueso.\n3. Vierte el agua y espera cuatro minutos.\n4. Baja el émbolo despacio.\n```choices\nPonme un timer de 4 minutos\n¿Qué molienda uso?\n```"),
    ("43-drawn-table", "Marte es el más parecido en duración del día.\n| Planeta | Día | Lunas |\n|---|---|---|\n| Tierra | 24 h | 1 |\n| Marte | 24.6 h | 2 |\n| Júpiter | 9.9 h | 95 |"),
    ("43-drawn-bars", "El Nilo y el Amazonas son los más largos.\n```bars\nNilo | 6650 km\nAmazonas | 6400 km\nYangtsé | 6300 km\nDanubio | 2850 km\n```"),
];
const REQUESTS: [(&str, &str); 4] = [("41-help", "ayuda"), ("43-calculator", "cuánto es 15% de 340"), ("43-clips", "qué copié"), ("43-weather", "qué clima hace")];

/// Saves one picture per view and quits. A part, `pages`, `answers`, `strips` or `windows`, can run next to the others.
/// The interface can be in any language; the invented data is in Spanish.
pub fn take(folder: PathBuf, part: Option<String>, locale: Option<String>) -> Result<(), Box<dyn Error>> {
    fs::create_dir_all(&folder)?;
    let app = App::new(Store::nowhere(), pretend::adapters(), locale.as_deref().unwrap_or(pretend::LOCALE), true)?;
    let clock = Timer::default();
    let weak = Rc::downgrade(&app);
    clock.start(TimerMode::Repeated, Duration::from_secs(1), move || { if let Some(app) = weak.upgrade() { app.tick() } });
    app.window().window().set_size(ISLAND);
    app.window().show()?;
    slint::spawn_local(async move {
        if let Err(error) = visit(&app, &folder, part.as_deref()).await {
            eprintln!("Kaleido could not take its pictures: {error}");
        }
        let _ = slint::quit_event_loop();
    })?;
    slint::run_event_loop_until_quit()?;
    Ok(())
}

async fn visit(app: &Rc<App>, folder: &Path, part: Option<&str>) -> Result<(), Box<dyn Error>> {
    let wants = |name: &str| part.is_none_or(|part| part == name);
    if wants("pages") {
        visit_pages(app, folder).await?;
    }
    if !wants("pages") {
        post_notice(app);
    }
    app.pin(true);
    app.expand(false);
    app.show_page(Page::Assistant);
    if wants("answers") {
        visit_answers(app, folder).await?;
    }
    if wants("strips") {
        visit_strips(app, folder).await?;
    }
    if wants("windows") {
        visit_windows(app, folder).await?;
    }
    Ok(())
}

fn post_notice(app: &Rc<App>) {
    app.engine().borrow_mut().post_notice(NoticeKind::AgentFinished, "sample".into(), "Refactor the whole settings window and every test that touches it".into(), String::new());
    app.refresh();
}

async fn visit_pages(app: &Rc<App>, folder: &Path) -> Result<(), Box<dyn Error>> {
    let shoot = |name: &str| save(app.window(), folder, name);
    wait(1.5).await;
    shoot("00-collapsed")?;
    post_notice(app);
    wait(0.9).await;
    shoot("01-long-name")?;
    [PieceKind::Todo, PieceKind::Focus, PieceKind::Agent, PieceKind::Meeting, PieceKind::Todo].into_iter().for_each(|kind| app.record(kind));
    app.pretend_agents(&[AgentKind::ClaudeCode]);
    app.pin(true);
    app.expand(false);
    for (page, name) in [(Page::Assistant, "10-assistant"), (Page::Day, "11-day"), (Page::Music, "12-music"), (Page::Mac, "13-mac"), (Page::Agents, "14-agents")] {
        app.show_page(page);
        wait(1.2).await;
        shoot(name)?;
    }
    app.engine().borrow_mut().start_timer(25);
    app.show_page(Page::Day);
    wait(1.2).await;
    shoot("20-timer")?;
    app.show_page(Page::Assistant);
    app.ask("Agenda junta con Ana el lunes a las 4 por media hora");
    wait(1.0).await;
    shoot("21-confirm")?;
    app.tell(AssistantEvent::Cancelled);
    Ok(())
}

async fn visit_answers(app: &Rc<App>, folder: &Path) -> Result<(), Box<dyn Error>> {
    for text in pretend::copied() {
        app.engine().borrow_mut().record_clip(text, false);
    }
    app.ask("¿Por qué el cielo es azul?");
    wait(1.0).await;
    save(app.window(), folder, "40-unanswered")?;
    for (name, request) in REQUESTS {
        app.tell(AssistantEvent::Cancelled);
        app.ask(request);
        wait(1.0).await;
        save(app.window(), folder, name)?;
    }
    for (name, answer) in DRAWINGS {
        app.tell(AssistantEvent::Cancelled);
        app.tell(AssistantEvent::Counted { text: answer.into() });
        wait(1.0).await;
        save(app.window(), folder, name)?;
    }
    app.tell(AssistantEvent::Cancelled);
    Ok(())
}

async fn visit_strips(app: &Rc<App>, folder: &Path) -> Result<(), Box<dyn Error>> {
    let shoot = |name: &str| save(app.window(), folder, name);
    app.join_call(Some(Call { channel_id: "1".into(), channel: "Lounge".into(), is_muted: true, is_deafened: false }));
    app.shelve(vec!["/Applications/Calendar.app".into(), "/etc/hosts".into()]);
    wait(1.0).await;
    shoot("49-call-and-shelf")?;
    pretend::download(pretend::two_files());
    wait(2.2).await;
    shoot("49-downloads")?;
    app.window().global::<crate::ui::StripState>().invoke_shelf_cleared();
    app.pin(false);
    app.collapse();
    wait(1.4).await;
    shoot("49-call-closed")?;
    pretend::download(Vec::new());
    app.join_call(None);
    app.pin(true);
    app.watch_studio(Studio { is_recording: true, is_live: true });
    app.pretend_chat(pretend::chat());
    app.expand(false);
    app.show_page(Page::Assistant);
    wait(2.0).await;
    shoot("49-on-air")?;
    app.pin(false);
    app.collapse();
    wait(1.4).await;
    shoot("49-on-air-closed")?;
    app.pin(true);
    app.watch_studio(Studio::default());
    PLAYS.store(true, Ordering::Relaxed);
    app.expand(false);
    app.show_panel(MusicPanel::Lyrics);
    wait(3.0).await;
    shoot("49-lyrics")?;
    app.show_panel(MusicPanel::Mixer);
    wait(1.0).await;
    let music = app.window().global::<crate::ui::MusicState>();
    music.invoke_volume_changed("Música".into(), 40);
    music.invoke_volume_changed("Safari".into(), 0);
    wait(1.5).await;
    shoot("49-mixer")?;
    app.show_panel(MusicPanel::None);
    PLAYS.store(false, Ordering::Relaxed);
    app.watch_studio(Studio { is_live: true, ..Studio::default() });
    app.pretend_chat(pretend::chat());
    app.show_page(Page::Assistant);
    for (theme, name) in Theme::ALL.into_iter().zip(["black", "graphite", "dusk", "ocean", "forest", "orchid"]) {
        app.prefer(|settings| settings.theme = theme);
        app.refresh();
        wait(1.6).await;
        shoot(&format!("49-chat-{name}"))?;
    }
    app.prefer(|settings| settings.theme = Theme::Black);
    app.watch_studio(Studio::default());
    let _ = app.show_chat(false);
    Ok(())
}

async fn visit_windows(app: &Rc<App>, folder: &Path) -> Result<(), Box<dyn Error>> {
    app.prefer(|settings| settings.work_hours_enabled = true);
    app.pretend_agents(&AgentKind::ALL);
    app.show_settings(Some(SettingsPage::General));
    let settings = app.settings_window().ok_or("the settings did not open")?;
    settings.show()?;
    for (page, name) in [
        (SettingsPage::General, "general"), (SettingsPage::Appearance, "appearance"), (SettingsPage::Assistant, "assistant"),
        (SettingsPage::Presence, "presence"), (SettingsPage::Connections, "connections"), (SettingsPage::About, "about"),
    ] {
        app.show_settings(Some(page));
        wait(0.8).await;
        save(&settings, folder, &format!("5-settings-{name}"))?;
    }
    // The voice is below the fold of its page.
    app.prefer(|settings| settings.speech.enabled = true);
    app.show_settings(Some(SettingsPage::Assistant));
    settings.global::<crate::ui::SettingsState>().set_scroll(1000.0);
    wait(0.8).await;
    save(&settings, folder, "5-settings-voice")?;
    settings.hide()?;
    app.show_welcome();
    let welcome = app.welcome_window().ok_or("the welcome did not open")?;
    welcome.show()?;
    for (seconds, name) in [(2.2, "29-greeting"), (3.5, "30-greeting")] {
        wait(seconds).await;
        save(&welcome, folder, name)?;
    }
    for page in 1..=4 {
        app.move_welcome(1);
        wait(1.6).await;
        save(&welcome, folder, &format!("3{page}-onboarding"))?;
    }
    welcome.hide()?;
    Ok(())
}

async fn wait(seconds: f64) {
    let (done, end) = tokio::sync::oneshot::channel();
    Timer::single_shot(Duration::from_secs_f64(seconds), move || { let _ = done.send(()); });
    let _ = end.await;
}

fn save(window: &impl ComponentHandle, folder: &Path, name: &str) -> Result<(), Box<dyn Error>> {
    let picture = window.window().take_snapshot()?;
    let file = fs::File::create(folder.join(format!("{name}.png")))?;
    let mut encoder = png::Encoder::new(io::BufWriter::new(file), picture.width(), picture.height());
    encoder.set_color(png::ColorType::Rgba);
    encoder.write_header()?.write_image_data(picture.as_bytes())?;
    Ok(())
}
