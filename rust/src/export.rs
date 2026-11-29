use crate::pdf;
use crate::render::{self, Overview};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub const FORMATS: [&str; 3] = ["pdf", "md", "org"];

pub enum Delivery {
    Open(PathBuf),
    Sent(String),
}

fn setting(name: &str) -> String {
    env::var(name).unwrap_or_default()
}

pub fn slug(text: &str) -> String {
    let dashed: String = text.chars().map(|c| if c.is_alphanumeric() { c } else { '-' }).collect();
    dashed.split('-').filter(|part| !part.is_empty()).collect::<Vec<_>>().join("-")
}

fn write_text(path: &Path, text: String) -> Result<(), String> {
    fs::write(path, text).map_err(|error| format!("{}: {error}", path.display()))
}

pub fn write(dir: &Path, overview: &Overview, format: &str) -> Result<PathBuf, String> {
    let folder = dir.join("export");
    let path = folder.join(format!("{}.{format}", slug(&overview.title)));
    fs::create_dir_all(&folder).map_err(|error| format!("{}: {error}", folder.display()))?;
    match format {
        "md" => write_text(&path, render::markdown(overview))?,
        "org" => write_text(&path, render::org(overview))?,
        "pdf" => pdf::write(overview, pdf::page_named(&setting("pdf_page")), &pdf::font_path(&setting("pdf_font"))?, &path)?,
        other => return Err(format!("unknown export format {other:?}")),
    }
    Ok(path)
}

fn send(command: &str, path: &Path) -> Result<String, String> {
    let script = format!("{command} \"$1\"");
    let output = Command::new("/bin/sh").args(["-c", &script, "ariadne"]).arg(path).output();
    match output {
        Ok(output) if output.status.success() => Ok(format!("Sent {}", path.display())),
        Ok(output) => Err(format!("send command failed: {}", String::from_utf8_lossy(&output.stderr).trim())),
        Err(error) => Err(format!("send command failed: {error}")),
    }
}

pub fn deliver(path: PathBuf, format: &str) -> Result<Delivery, String> {
    let command = setting("pdf_command");
    if format == "pdf" && !command.trim().is_empty() {
        return send(command.trim(), &path).map(Delivery::Sent);
    }
    Ok(Delivery::Open(path))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugs_titles_into_file_names() {
        for (title, expected) in [("Open · #home tap · 2026-11-29", "Open-home-tap-2026-11-29"), ("  ", ""), ("Стаття про EDN", "Стаття-про-EDN")] {
            assert_eq!(slug(title), expected, "slug should turn {title:?} into {expected:?}");
        }
    }

    #[test]
    fn writes_text_exports_under_the_export_folder() {
        let dir = env::temp_dir().join(format!("ariadne-export-test-{}", std::process::id()));
        let overview = Overview { title: "Open · 2026-11-29".into(), sections: Vec::new(), time: Vec::new() };
        for (format, expected) in [("md", "# Open · 2026-11-29\n"), ("org", "#+TITLE: Open · 2026-11-29\n")] {
            let path = write(&dir, &overview, format).unwrap();
            assert_eq!(path, dir.join("export").join(format!("Open-2026-11-29.{format}")), "write should name the file after the title");
            assert_eq!(fs::read_to_string(&path).unwrap(), expected, "write should render the {format} overview");
        }
        assert!(write(&dir, &overview, "docx").is_err(), "write should reject unknown formats");
    }
}
