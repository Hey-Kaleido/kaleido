//! Picture of a web video, from its address.

const HOSTS: [&str; 4] = ["www.youtube.com", "youtube.com", "m.youtube.com", "music.youtube.com"];
const ID_LENGTH: usize = 11;

/// Address of the public picture of a YouTube video. None for any other page.
pub fn video_thumbnail(address: &str) -> Option<String> {
    let (host, rest) = address.strip_prefix("https://")?.split_once('/')?;
    let (path, query) = rest.split_once('?').unwrap_or((rest, ""));
    let id = if host == "youtu.be" {
        path
    } else if !HOSTS.contains(&host) {
        return None;
    } else if path == "watch" {
        query.split(['&', '#']).find_map(|pair| pair.strip_prefix("v="))?
    } else {
        ["shorts/", "live/", "embed/"].iter().find_map(|start| path.strip_prefix(start))?
    };
    let id = id.split(['/', '#']).next()?;
    let is_id = id.len() == ID_LENGTH && id.chars().all(|letter| letter.is_ascii_alphanumeric() || matches!(letter, '-' | '_'));
    is_id.then(|| format!("https://i.ytimg.com/vi/{id}/mqdefault.jpg"))
}
