//! Only a real video address leads to a picture.
use kaleido_domain::video_thumbnail;

#[test]
fn every_kind_of_video_address_works() {
    let picture = Some("https://i.ytimg.com/vi/dQw4w9_WgX-/mqdefault.jpg".to_owned());
    for address in [
        "https://www.youtube.com/watch?v=dQw4w9_WgX-",
        "https://www.youtube.com/watch?list=abc&v=dQw4w9_WgX-&t=10s",
        "https://music.youtube.com/watch?v=dQw4w9_WgX-#top",
        "https://youtu.be/dQw4w9_WgX-?si=x",
        "https://www.youtube.com/shorts/dQw4w9_WgX-",
    ] {
        assert_eq!(video_thumbnail(address), picture, "{address}");
    }
}

#[test]
fn nothing_else_becomes_an_address() {
    for address in [
        "https://example.com/watch?v=dQw4w9_WgX-",
        "https://www.youtube.com.example.com/watch?v=dQw4w9_WgX-",
        "https://www.youtube.com/watch?v=../../../etc",
        "https://www.youtube.com/feed/history",
        "http://www.youtube.com/watch?v=dQw4w9_WgX-",
        "",
    ] {
        assert_eq!(video_thumbnail(address), None, "{address}");
    }
}
