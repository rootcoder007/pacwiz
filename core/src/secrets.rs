//! API keys, kept out of config.json: PACWIZ_HOME/keys.env, one NAME=value per line, readable by
//! the owner only (0600, in a 0700 folder). Only the names in NAMES are read or written; a file
//! that others can read is refused, as ssh refuses a loose private key. Keys are never printed:
//! `pacwiz config` shows which are set, not their values. The sudo password is never asked for,
//! read or stored by pacwiz at all (sudo reads it from the terminal itself).

use std::path::{Path, PathBuf};

/// The keys pacwiz knows: the environment variable each provider reads.
pub const NAMES: [&str; 11] = [
    "ANTHROPIC_API_KEY",
    "OPENAI_API_KEY",
    "OPENROUTER_API_KEY",
    "GEMINI_API_KEY",
    "DEEPSEEK_API_KEY",
    "XAI_API_KEY",
    "MODEL_API_KEY",
    "META_API_KEY",
    "AWS_BEARER_TOKEN_BEDROCK",
    "OLLAMA_API_KEY",
    "PACWIZ_API_KEY",
];

/// A name keys.env may hold: one pacwiz knows, or one for a site's API (sent only to the hosts
/// keyhosts gives it, egress.rs), like CENSUS_API_KEY.
pub fn name_ok(k: &str) -> bool {
    NAMES.contains(&k)
        || ((3..=64).contains(&k.len())
            && k.starts_with(|c: char| c.is_ascii_uppercase())
            && k.chars()
                .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
            // never PATH, LD_PRELOAD and the like: the name becomes a variable in the sandbox
            && ["_KEY", "_TOKEN", "_SECRET"].iter().any(|e| k.ends_with(e)))
}

pub fn path(home: &Path) -> PathBuf {
    home.join("keys.env")
}

/// A value worth storing: one line, printable, no spaces or quotes, a sane length.
pub fn valid(v: &str) -> bool {
    (8..=512).contains(&v.len())
        && v.chars()
            .all(|c| c.is_ascii_graphic() && c != '"' && c != '\'')
}

#[cfg(unix)]
fn private(p: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(p).is_ok_and(|m| m.permissions().mode() & 0o077 == 0)
}

#[cfg(not(unix))]
fn private(_: &Path) -> bool {
    true // ponytail: Windows keeps %USERPROFILE% private by default; ACL checks when someone needs them
}

/// The stored keys, or an error that says why the file was not read.
pub fn read(home: &Path) -> Result<Vec<(String, String)>, String> {
    let p = path(home);
    let Ok(s) = std::fs::read_to_string(&p) else {
        return Ok(vec![]);
    };
    if !private(&p) {
        return Err(format!(
            "{} can be read by others; fix it with `chmod 600 {}`. Keys in it were not loaded.",
            p.display(),
            p.display()
        ));
    }
    Ok(s.lines()
        .filter_map(|l| l.split_once('='))
        .filter(|(k, v)| name_ok(k.trim()) && valid(v.trim()))
        .map(|(k, v)| (k.trim().to_string(), v.trim().to_string()))
        .collect())
}

/// Put stored keys into the environment, unless the environment already has them.
pub fn apply(home: &Path) {
    match read(home) {
        Ok(ks) => {
            // provider keys only: a site's key stays out of the environment (egress.rs sends it)
            for (k, v) in ks.into_iter().filter(|(k, _)| NAMES.contains(&k.as_str())) {
                if std::env::var_os(&k).is_none() {
                    std::env::set_var(k, v);
                }
            }
        }
        Err(e) => eprintln!("pacwiz: {e}"),
    }
}

/// Store (or replace) one key. The file is created 0600 before anything is written to it.
pub fn set(home: &Path, name: &str, value: &str) -> Result<(), String> {
    if !name_ok(name) {
        return Err(format!("{name} is not a key pacwiz stores"));
    }
    if !valid(value) {
        return Err("that does not look like an API key (one line, no spaces or quotes)".into());
    }
    let mut ks: Vec<(String, String)> = read(home).unwrap_or_default();
    ks.retain(|(k, _)| k != name);
    ks.push((name.to_string(), value.to_string()));
    let body: String = ks.iter().map(|(k, v)| format!("{k}={v}\n")).collect();
    write_private(&path(home), &body)
}

pub fn remove(home: &Path, name: &str) -> Result<bool, String> {
    let mut ks = read(home)?;
    let n = ks.len();
    ks.retain(|(k, _)| k != name);
    let body: String = ks.iter().map(|(k, v)| format!("{k}={v}\n")).collect();
    write_private(&path(home), &body)?;
    Ok(ks.len() != n)
}

fn write_private(p: &Path, body: &str) -> Result<(), String> {
    let dir = p.parent().ok_or("no folder for the key file")?;
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let tmp = p.with_extension("tmp");
    let _ = std::fs::remove_file(&tmp);
    let mut o = std::fs::OpenOptions::new();
    o.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
        o.mode(0o600);
        let _ = std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700));
    }
    use std::io::Write;
    let mut f = o.open(&tmp).map_err(|e| e.to_string())?;
    f.write_all(body.as_bytes()).map_err(|e| e.to_string())?;
    f.sync_all().map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, p).map_err(|e| e.to_string())
}

/// Which keys are set, and where from: for `pacwiz config` and `pacwiz doctor`. Never the value.
pub fn status(home: &Path) -> Vec<(String, &'static str)> {
    let stored: Vec<String> = read(home)
        .unwrap_or_default()
        .into_iter()
        .map(|(k, _)| k)
        .collect();
    NAMES
        .iter()
        .filter_map(|k| {
            if stored.iter().any(|s| s == k) {
                Some((k.to_string(), "keys.env"))
            } else if std::env::var_os(k).is_some() {
                Some((k.to_string(), "environment"))
            } else {
                None
            }
        })
        .collect()
}

/// Read a line from the terminal without echoing it (for keys). None when there is no terminal.
#[cfg(unix)]
pub fn hidden(prompt: &str) -> Option<String> {
    use std::io::{BufRead, Write};
    let tty = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open("/dev/tty")
        .ok()?;
    let stty = |a: &str| {
        std::process::Command::new("stty")
            .arg(a)
            .stdin(tty.try_clone().ok()?)
            .status()
            .ok()
    };
    // echo comes back on every path out, including a panic
    struct Echo<F: Fn()>(F);
    impl<F: Fn()> Drop for Echo<F> {
        fn drop(&mut self) {
            (self.0)();
        }
    }
    let mut out = tty.try_clone().ok()?;
    let _ = write!(out, "{prompt}");
    let _ = out.flush();
    stty("-echo")?;
    let _echo = Echo(|| {
        let _ = stty("echo");
    });
    let mut line = String::new();
    std::io::BufReader::new(tty.try_clone().ok()?)
        .read_line(&mut line)
        .ok()?;
    let _ = writeln!(out);
    Some(line.trim().to_string())
}

#[cfg(not(unix))]
pub fn hidden(prompt: &str) -> Option<String> {
    use std::io::{BufRead, Write};
    eprint!("{prompt}(typed text shows) ");
    let _ = std::io::stderr().flush();
    std::io::stdin()
        .lock()
        .lines()
        .next()?
        .ok()
        .map(|l| l.trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn a_key_file_others_can_read_is_not_private() {
        use std::os::unix::fs::PermissionsExt;
        let p = std::env::temp_dir().join(format!("pacwiz-private-{}", std::process::id()));
        std::fs::write(&p, "K=v").unwrap();
        std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o600)).unwrap();
        assert!(private(&p));
        std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o644)).unwrap();
        assert!(!private(&p));
        std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o620)).unwrap();
        assert!(!private(&p));
        std::fs::remove_file(&p).unwrap();
        assert!(!private(&p), "a missing file is not private");
    }

    #[test]
    fn keys_are_private_validated_and_never_other_names() {
        let h = std::env::temp_dir().join(format!("pacwiz-keys-{}", crate::lab::now_id()));
        assert!(set(&h, "PATH", "abcdefghij").is_err());
        assert!(set(&h, "LD_PRELOAD", "abcdefghij").is_err());
        assert!(name_ok("CENSUS_API_KEY") && !name_ok("census_key"));
        assert!(set(&h, "OPENAI_API_KEY", "short").is_err());
        assert!(set(&h, "OPENAI_API_KEY", "sk-abc def ghi").is_err());
        assert!(set(&h, "OPENAI_API_KEY", "sk-line1\nEVIL=1").is_err());
        set(&h, "OPENAI_API_KEY", "sk-test-0123456789").unwrap();
        set(&h, "OPENAI_API_KEY", "sk-test-9876543210").unwrap();
        assert_eq!(
            read(&h).unwrap(),
            vec![("OPENAI_API_KEY".into(), "sk-test-9876543210".into())]
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let m = std::fs::metadata(path(&h)).unwrap().permissions().mode();
            assert_eq!(m & 0o777, 0o600);
            // loosened by hand: refused, not read
            std::fs::set_permissions(path(&h), std::fs::Permissions::from_mode(0o644)).unwrap();
            assert!(read(&h).is_err());
            std::fs::set_permissions(path(&h), std::fs::Permissions::from_mode(0o600)).unwrap();
        }
        // a line someone added by hand with another name is ignored
        let mut s = std::fs::read_to_string(path(&h)).unwrap();
        s.push_str("LD_PRELOAD=/tmp/evil.so\n");
        std::fs::write(path(&h), s).unwrap();
        assert_eq!(read(&h).unwrap().len(), 1);
        assert!(remove(&h, "OPENAI_API_KEY").unwrap());
        assert!(read(&h).unwrap().is_empty());
        let _ = std::fs::remove_dir_all(&h);
    }

    /// the stored keys go into the environment: tests that touch it, one at a time
    static ENV: std::sync::Mutex<()> = std::sync::Mutex::new(());

    fn home(tag: &str) -> PathBuf {
        let h = std::env::temp_dir().join(format!("pacwiz-keys-{tag}-{}", crate::lab::now_id()));
        std::fs::create_dir_all(&h).unwrap();
        h
    }

    #[test]
    fn stored_keys_fill_the_environment_only_where_it_is_empty() {
        // PACWIZ_API_KEY: read only with PACWIZ_BASE_URL, so no other test picks a provider by it
        let _g = ENV.lock().unwrap_or_else(|e| e.into_inner());
        let h = home("apply");
        set(&h, "PACWIZ_API_KEY", "stored-pacwiz-key").unwrap();
        set(&h, "CENSUS_API_KEY", "a-site-key-12345").unwrap();
        std::env::remove_var("PACWIZ_API_KEY");
        std::env::remove_var("CENSUS_API_KEY");
        apply(&h);
        assert_eq!(
            std::env::var("PACWIZ_API_KEY").unwrap(),
            "stored-pacwiz-key"
        );
        assert!(
            std::env::var_os("CENSUS_API_KEY").is_none(),
            "a site's key stays out"
        );
        std::env::set_var("PACWIZ_API_KEY", "from-the-shell");
        apply(&h);
        assert_eq!(std::env::var("PACWIZ_API_KEY").unwrap(), "from-the-shell");
        // which are set, and from where; never the value
        let st = status(&h);
        assert_eq!(
            st.iter()
                .filter(|(k, _)| k == "PACWIZ_API_KEY")
                .collect::<Vec<_>>(),
            [&("PACWIZ_API_KEY".to_string(), "keys.env")]
        );
        assert!(!st.iter().any(|(k, _)| k == "CENSUS_API_KEY"));
        assert!(!format!("{st:?}").contains("stored-"));
        assert!(remove(&h, "PACWIZ_API_KEY").unwrap());
        assert!(status(&h).contains(&("PACWIZ_API_KEY".into(), "environment")));
        std::env::remove_var("PACWIZ_API_KEY");
        assert!(!status(&h).iter().any(|(k, _)| k == "PACWIZ_API_KEY"));
        let _ = std::fs::remove_dir_all(&h);
    }
}
