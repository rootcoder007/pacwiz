//! Editors: the Neovim and Obsidian plugins, kept in this program and written where each editor
//! loads them. `pacwiz editor install nvim` or `pacwiz editor install obsidian VAULT`.

use std::path::{Path, PathBuf};

const NVIM: [(&str, &str); 4] = [
    (
        "lua/pacwiz/init.lua",
        include_str!("../editors/nvim/lua/pacwiz/init.lua"),
    ),
    (
        "lua/pacwiz/health.lua",
        include_str!("../editors/nvim/lua/pacwiz/health.lua"),
    ),
    (
        "plugin/pacwiz.lua",
        include_str!("../editors/nvim/plugin/pacwiz.lua"),
    ),
    (
        "doc/pacwiz.txt",
        include_str!("../editors/nvim/doc/pacwiz.txt"),
    ),
];
const OBSIDIAN: [(&str, &str); 2] = [
    ("main.js", include_str!("../editors/obsidian/main.js")),
    (
        "manifest.json",
        include_str!("../editors/obsidian/manifest.json"),
    ),
];

/// Neovim's own package folder: plugins under pack/*/start load with no plugin manager.
fn nvim_dir() -> Result<PathBuf, String> {
    let data = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| {
            if cfg!(windows) {
                std::env::var_os("LOCALAPPDATA").map(|d| PathBuf::from(d).join("nvim-data"))
            } else {
                std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share"))
            }
        })
        .ok_or("no home folder")?;
    let base = if cfg!(windows) && std::env::var_os("XDG_DATA_HOME").is_none() {
        data
    } else {
        data.join("nvim")
    };
    Ok(base.join("site/pack/pacwiz/start/pacwiz"))
}

fn put(dir: &Path, files: &[(&str, &str)]) -> Result<(), String> {
    for (rel, body) in files {
        let p = dir.join(rel);
        std::fs::create_dir_all(p.parent().unwrap_or(dir))
            .map_err(|e| format!("{}: {e}", p.display()))?;
        std::fs::write(&p, body).map_err(|e| format!("{}: {e}", p.display()))?;
    }
    Ok(())
}

pub fn install(which: &str, arg: Option<&str>) -> Result<String, String> {
    match which {
        "nvim" | "neovim" | "vim" => {
            let d = match arg {
                Some(a) => PathBuf::from(a),
                None => nvim_dir()?,
            };
            put(&d, &NVIM)?;
            if which == "vim" {
                return Ok(format!("installed in {}: it needs Neovim 0.10 or later (vim.system); plain Vim cannot load it", d.display()));
            }
            Ok(format!(
                "installed in {}\nNeovim loads it at start: :Pacwiz QUESTION, :'<,'>Pacwiz (with the selection), :PacwizRun, :PacwizUp, :PacwizRepos, :PacwizLicense, :PacwizName NAME. :checkhealth pacwiz, :help pacwiz.",
                d.display()
            ))
        }
        "obsidian" => {
            let vault = PathBuf::from(
                arg.ok_or("pacwiz editor install obsidian VAULT: the vault's folder")?,
            );
            if !vault.join(".obsidian").is_dir() {
                return Err(format!(
                    "{} is not an Obsidian vault (it has no .obsidian folder)",
                    vault.display()
                ));
            }
            let d = vault.join(".obsidian/plugins/pacwiz");
            put(&d, &OBSIDIAN)?;
            Ok(format!(
                "installed in {}\nIn Obsidian: Settings, Community plugins, turn pacwiz on. Then the commands \"pacwiz: Ask about this note (or the selection)\" and \"pacwiz: Run the code block at the cursor\". Desktop only.",
                d.display()
            ))
        }
        _ => Err("pacwiz editor install nvim [DIR] | obsidian VAULT".into()),
    }
}

/// `pacwiz editor [install EDITOR [DIR]]`
pub fn cli(args: &[String]) -> Result<String, String> {
    match args.first().map(String::as_str) {
        Some("install") => install(
            args.get(1).map(String::as_str).unwrap_or(""),
            args.get(2).map(String::as_str),
        ),
        _ => Ok(format!(
            "editors pacwiz has plugins for:\n  nvim       Neovim 0.10+: {}\n  obsidian   Obsidian desktop: VAULT/.obsidian/plugins/pacwiz\n\npacwiz editor install nvim [DIR]\npacwiz editor install obsidian VAULT\n\nAny editor with MCP (Zed, VS Code, Cursor, Neovim through mcphub.nvim) can also run `pacwiz serve`.",
            nvim_dir().map(|d| d.display().to_string()).unwrap_or_default()
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plugins_are_written_where_editors_load_them() {
        let t = std::env::temp_dir().join(format!("pacwiz-editor-{}", std::process::id()));
        let n = t.join("nvim");
        install("nvim", Some(n.to_str().unwrap())).unwrap();
        assert!(n.join("plugin/pacwiz.lua").is_file() && n.join("lua/pacwiz/init.lua").is_file());
        assert!(
            install("obsidian", Some(t.join("novault").to_str().unwrap()))
                .unwrap_err()
                .contains("not an Obsidian vault")
        );
        std::fs::create_dir_all(t.join("vault/.obsidian")).unwrap();
        install("obsidian", Some(t.join("vault").to_str().unwrap())).unwrap();
        let m: serde_json::Value = serde_json::from_str(
            &std::fs::read_to_string(t.join("vault/.obsidian/plugins/pacwiz/manifest.json"))
                .unwrap(),
        )
        .unwrap();
        assert_eq!(m["id"], "pacwiz");
        assert_eq!(m["isDesktopOnly"], true);
        std::fs::remove_dir_all(&t).unwrap();
    }
}
