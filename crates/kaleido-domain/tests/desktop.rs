//! Widgets, the wallpaper and the quick controls, in both languages.
use jiff::{ZonedDateTime, civil::date, tz::TimeZone};
use kaleido_domain::{Command, SystemTool, Wallpaper, WallpaperMoment, Widget, WidgetKind, interpret, move_widget, wallpaper_moves, with_widget};

const AREA: (i32, i32) = (1440, 800);

fn read(input: &str) -> Command {
    let now: ZonedDateTime = date(2026, 12, 25).at(15, 0, 0, 0).to_zoned_datetime(TimeZone::UTC).unwrap();
    interpret(input, &now)
}

#[test]
fn widgets_never_cover_each_other() {
    let mut widgets = Vec::new();
    for kind in WidgetKind::ALL {
        widgets = with_widget(&widgets, kind, true, AREA);
    }
    assert_eq!((widgets.len(), widgets[0]), (6, Widget { kind: WidgetKind::Clock, x: 16, y: 16 }));
    for (index, one) in widgets.iter().enumerate() {
        for other in &widgets[index + 1..] {
            let ((width, height), (other_width, other_height)) = (one.kind.size(), other.kind.size());
            let apart = one.x + width <= other.x || other.x + other_width <= one.x || one.y + height <= other.y || other.y + other_height <= one.y;
            assert!(apart, "{one:?} {other:?}");
        }
    }
    assert_eq!(with_widget(&widgets, WidgetKind::Clock, true, AREA), widgets);
    assert_eq!(with_widget(&widgets, WidgetKind::Clock, false, AREA).len(), 5);
}

#[test]
fn a_moved_widget_lines_up_inside_the_screen() {
    let widgets = with_widget(&with_widget(&[], WidgetKind::Clock, true, AREA), WidgetKind::Focus, true, AREA);
    let place = |x, y| move_widget(&widgets, WidgetKind::Clock, x, y, AREA)[0];
    assert_eq!((place(603, 309).x, place(603, 309).y), (608, 304));
    assert_eq!((place(9000, -50).x, place(9000, -50).y), (1264, 16));
    let focus = widgets[1];
    assert_eq!(place(focus.x + 20, focus.y + 20), widgets[0]);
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
