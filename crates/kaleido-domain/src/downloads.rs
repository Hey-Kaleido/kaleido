const UNFINISHED: [&str; 5] = [".crdownload", ".download", ".part", ".partial", ".opdownload"];

/// Name to show for a file a browser is still writing. None when the browser has not given it one yet.
pub fn download_name(file: &str) -> Option<&str> {
    let name = UNFINISHED.iter().find_map(|ending| file.strip_suffix(ending)).unwrap_or(file).trim();
    let is_provisional = name != file && name.rsplit(' ').next().is_some_and(|end| end.len() > 3 && end.bytes().all(|letter| letter.is_ascii_digit())) && !name.contains('.');
    (!name.is_empty() && !is_provisional).then_some(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ending_of_an_unfinished_file_is_hidden() {
        for (file, name) in [
            ("report.pdf.crdownload", Some("report.pdf")), ("movie.mov.download", Some("movie.mov")), ("photo 2026.jpg.part", Some("photo 2026.jpg")),
            ("report.pdf", Some("report.pdf")), ("Notes 20261227", Some("Notes 20261227")),
        ] {
            assert_eq!(download_name(file), name, "{file}");
        }
    }

    #[test]
    fn a_provisional_name_is_not_a_name() {
        for file in ["Unconfirmed 733453.crdownload", "Sin confirmar 733453.crdownload", ".crdownload", ""] {
            assert_eq!(download_name(file), None, "{file}");
        }
    }
}
