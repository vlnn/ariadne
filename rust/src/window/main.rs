mod app;
mod drag;
mod layout;
mod model;

use eframe::egui;
use layout::Scale;

fn scale_named(word: &str) -> Option<Scale> {
    Scale::ALL.into_iter().find(|scale| scale.name().eq_ignore_ascii_case(word))
}

// a scale may lead the line the panel passes on: `week #home` opens on this week, filtered to #home
fn asked(words: &[String]) -> (Scale, String) {
    let scale = words.first().and_then(|word| scale_named(word));
    (scale.unwrap_or(Scale::Month), words[usize::from(scale.is_some())..].join(" "))
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions { viewport: egui::ViewportBuilder::default().with_inner_size([1360.0, 820.0]).with_title("Ariadne timeline"), ..Default::default() };
    let words: Vec<String> = std::env::args().skip(1).flat_map(|word| word.split_whitespace().map(String::from).collect::<Vec<_>>()).collect();
    let (scale, search) = asked(&words);
    eframe::run_native("Ariadne timeline", options, Box::new(move |_| Ok(Box::new(app::App::new(search, scale)))))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_scale_may_lead_the_line_and_the_rest_is_the_filter() {
        let cases = [("", Scale::Month, ""), ("#home", Scale::Month, "#home"), ("week #home tap", Scale::Week, "#home tap"), ("Year", Scale::Year, ""), ("tap week", Scale::Month, "tap week")];
        for (line, scale, search) in cases {
            let words: Vec<String> = line.split_whitespace().map(String::from).collect();
            assert_eq!(asked(&words), (scale, search.to_string()), "{line:?} should open on that scale with that filter");
        }
    }
}
