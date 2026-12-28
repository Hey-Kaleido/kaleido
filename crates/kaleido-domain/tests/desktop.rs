//! Widgets, the wallpaper and the quick controls, in both languages.
use jiff::{ZonedDateTime, civil::date, tz::TimeZone};
use kaleido_domain::{Command, SystemTool, Wallpaper, WallpaperMoment, WidgetKind, interpret, wallpaper_moves};

fn read(input: &str) -> Command {
    let now: ZonedDateTime = date(2026, 12, 25).at(15, 0, 0, 0).to_zoned_datetime(TimeZone::UTC).unwrap();
    interpret(input, &now)
}

#[test]
fn files_become_wallpapers_and_rest_when_nobody_looks() {
    assert_eq!(Wallpaper::from_file("/a/b.HEIC"), Some(Wallpaper::Picture("/a/b.HEIC".into())));
    assert_eq!(Wallpaper::from_file("/a/b.mp4"), Some(Wallpaper::Movie("/a/b.mp4".into())));
    assert_eq!(Wallpaper::from_file("/a/b.exe"), None);
    assert!(wallpaper_moves(WallpaperMoment::default()));
    for moment in [
        WallpaperMoment { is_covered: true, ..Default::default() }, WallpaperMoment { saves_power: true, ..Default::default() },
        WallpaperMoment { reduces_motion: true, ..Default::default() },
    ] {
        assert!(!wallpaper_moves(moment));
    }
}

#[test]
fn the_desktop_changes_by_asking() {
    for (input, kind, on) in [
        ("pon el widget del reloj", WidgetKind::Clock, true), ("quita el widget de música", WidgetKind::Music, false),
        ("add the calendar widget", WidgetKind::Day, true), ("hide the timer widget", WidgetKind::Focus, false),
        ("muéstrame un widget de la semana", WidgetKind::Week, true), ("close the memory widget", WidgetKind::Load, false),
    ] {
        assert_eq!(read(input), Command::SetWidget { kind, on }, "{input}");
    }
    for input in ["cambia el fondo de pantalla", "change my wallpaper", "widgets", "abre los widgets"] {
        assert_eq!(read(input), Command::ShowDesktop, "{input}");
    }
    assert!(matches!(read("busca fondos de pantalla de gatos"), Command::System { tool: SystemTool::Search { .. } }));
    assert!(matches!(read("anota comprar el widget del reloj"), Command::System { tool: SystemTool::CreateNote { .. } }));
}

#[test]
fn quick_controls_open_and_switch() {
    for input in ["abre los controles", "controles rápidos", "show me the quick controls", "open the control center"] {
        assert_eq!(read(input), Command::ShowControls, "{input}");
    }
    for (input, tool) in [
        ("apaga el wifi", SystemTool::SetWifi { on: false }), ("prende el wi-fi", SystemTool::SetWifi { on: true }),
        ("turn off the wifi", SystemTool::SetWifi { on: false }), ("turn wi-fi on", SystemTool::SetWifi { on: true }),
        ("apaga el bluetooth", SystemTool::OpenBluetooth), ("turn on bluetooth", SystemTool::OpenBluetooth),
    ] {
        assert_eq!(read(input), Command::System { tool }, "{input}");
    }
}
