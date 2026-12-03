// Web links must open through `ui::external_link::open_in_browser`. On Windows,
// `gio::AppInfo::launch_default_for_uri` could not resolve the browser and the
// upgrade links did nothing, while `gtk4::show_uri` works on every platform.

use std::path::{Path, PathBuf};

fn source_files(dir: &Path, files: &mut Vec<PathBuf>) -> anyhow::Result<()> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        anyhow::bail!("cannot list {}", dir.display());
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            source_files(&path, files)?;
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            files.push(path);
        }
    }
    Ok(())
}

#[test]
fn web_links_do_not_use_gio_default_launcher() -> anyhow::Result<()> {
    let src = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    source_files(&src, &mut files)?;
    anyhow::ensure!(
        !files.is_empty(),
        "no source file found in {}",
        src.display()
    );

    let offenders: Vec<String> = files
        .iter()
        .filter_map(|path| {
            let content = std::fs::read_to_string(path).ok()?;
            content
                .lines()
                .any(|line| {
                    let code = line.trim_start();
                    !code.starts_with("//") && code.contains("launch_default_for_uri")
                })
                .then(|| path.display().to_string())
        })
        .collect();
    anyhow::ensure!(
        offenders.is_empty(),
        "use ui::external_link::open_in_browser instead of \
         gio::AppInfo::launch_default_for_uri in: {offenders:?}"
    );
    Ok(())
}
