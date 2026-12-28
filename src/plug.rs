//! Being an add-on of Smooth. Smooth looks in a folder of its own for small files that say what an add-on is called and
//! how it is started, stopped and set up. The user switches it on there.
use std::path::{Path, PathBuf};

fn smooth_home() -> Option<PathBuf> {
    std::env::var_os("SMOOTH_HOME").map(PathBuf::from).or_else(|| std::env::var_os("LOCALAPPDATA").map(|p| PathBuf::from(p).join("Smooth")))
}
fn file() -> Option<PathBuf> {
    smooth_home().map(|h| h.join("addons").join("purrch.toml"))
}
/// Whether Smooth has ever run here.
pub fn possible() -> bool {
    smooth_home().is_some_and(|h| h.is_dir())
}

fn text(exe: &Path) -> String {
    // A literal string of TOML: backslashes stay what they are.
    format!("name = \"Purrch\"\nabout = \"A little cat that lives on the bar\"\nprogram = '{}'\nstart = [\"--plugin\"]\nstop = [\"--quit\"]\nsettings = [\"--settings\"]\n", exe.display())
}
/// Whether it is this program that Smooth knows.
pub fn plugged() -> bool {
    let (Some(f), Ok(exe)) = (file(), std::env::current_exe()) else { return false };
    std::fs::read_to_string(f).is_ok_and(|t| t == text(&exe))
}
pub fn plug(on: bool) -> std::io::Result<()> {
    let f = file().ok_or(std::io::ErrorKind::NotFound)?;
    if !on {
        return std::fs::remove_file(f);
    }
    if let Some(d) = f.parent() {
        std::fs::create_dir_all(d)?;
    }
    std::fs::write(f, text(&std::env::current_exe()?))
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_path_is_written_as_it_is() {
        let t = super::text(std::path::Path::new(r"D:\Apps\[Only]\purrch.exe"));
        assert!(t.contains(r"program = 'D:\Apps\[Only]\purrch.exe'"));
    }
}
