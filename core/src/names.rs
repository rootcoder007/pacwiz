//! Is a name free? Before naming a library, every registry and distribution it might one day go
//! to is asked at once whether the name is taken: language registries, system distributions,
//! app stores and hosts. Each answer is taken, free, or unknown (a timeout or an error is never
//! read as free). `pacwiz name NAME...`, and the `names` tool for the model.

use serde_json::{json, Value};
use std::time::{Duration, Instant};

/// How a registry says a name is taken: its status (200 taken, 404 free), or its body.
enum Judge {
    /// 200 taken; these codes free
    Status(&'static [u16]),
    Body(fn(&str) -> bool),
}
const FREE: &[u16] = &[404, 410];

struct Reg {
    name: &'static str,
    /// the addresses to ask; taken if any says so
    urls: fn(&str) -> Vec<String>,
    /// the page a person reads, for a taken name
    page: fn(&str) -> String,
    judge: Judge,
}

fn one(u: String) -> Vec<String> {
    vec![u]
}

const REGS: &[Reg] = &[
    Reg {
        name: "crates.io",
        urls: |n| one(format!("https://crates.io/api/v1/crates/{n}")),
        page: |n| format!("https://crates.io/crates/{n}"),
        judge: Judge::Status(FREE),
    },
    Reg {
        name: "PyPI",
        urls: |n| one(format!("https://pypi.org/pypi/{n}/json")),
        page: |n| format!("https://pypi.org/project/{n}/"),
        judge: Judge::Status(FREE),
    },
    Reg {
        name: "npm",
        urls: |n| one(format!("https://registry.npmjs.org/{}", n.to_lowercase())),
        page: |n| format!("https://www.npmjs.com/package/{}", n.to_lowercase()),
        judge: Judge::Status(FREE),
    },
    Reg {
        name: "CRAN",
        urls: |n| one(format!("https://crandb.r-pkg.org/{n}")),
        page: |n| format!("https://cran.r-project.org/package={n}"),
        judge: Judge::Status(FREE),
    },
    Reg {
        name: "Bioconductor",
        urls: |n| {
            ["bioc", "data/experiment", "data/annotation", "workflows"]
                .iter()
                .map(|k| format!("https://bioconductor.org/packages/release/{k}/html/{n}.html"))
                .collect()
        },
        page: |n| format!("https://bioconductor.org/packages/{n}/"),
        judge: Judge::Status(FREE),
    },
    Reg {
        name: "r-universe",
        urls: |n| {
            one(format!(
                "https://r-universe.dev/api/search?q=package:{n}&limit=1"
            ))
        },
        page: |n| format!("https://r-universe.dev/search?q=package:{n}"),
        judge: Judge::Body(|b| !b.contains("\"results\": []") && b.contains("\"Package\"")),
    },
    Reg {
        name: "RubyGems",
        urls: |n| one(format!("https://rubygems.org/api/v1/gems/{n}.json")),
        page: |n| format!("https://rubygems.org/gems/{n}"),
        judge: Judge::Status(FREE),
    },
    Reg {
        name: "Maven Central",
        urls: |n| {
            one(format!(
                "https://search.maven.org/solrsearch/select?q=a:{n}&rows=1&wt=json"
            ))
        },
        page: |n| format!("https://central.sonatype.com/search?q=a:{n}"),
        judge: Judge::Body(|b| {
            serde_json::from_str::<Value>(b)
                .ok()
                .and_then(|v| v["response"]["numFound"].as_u64())
                .is_some_and(|c| c > 0)
        }),
    },
    Reg {
        name: "NuGet",
        urls: |n| {
            one(format!(
                "https://api.nuget.org/v3-flatcontainer/{}/index.json",
                n.to_lowercase()
            ))
        },
        page: |n| format!("https://www.nuget.org/packages/{n}"),
        judge: Judge::Status(FREE),
    },
    Reg {
        name: "Packagist (vendor)",
        urls: |n| {
            one(format!(
                "https://packagist.org/packages/list.json?vendor={}",
                n.to_lowercase()
            ))
        },
        page: |n| format!("https://packagist.org/packages/{}/", n.to_lowercase()),
        judge: Judge::Body(|b| !b.contains("\"packageNames\":[]")),
    },
    Reg {
        name: "Hex",
        urls: |n| one(format!("https://hex.pm/api/packages/{n}")),
        page: |n| format!("https://hex.pm/packages/{n}"),
        judge: Judge::Status(FREE),
    },
    Reg {
        name: "pub.dev",
        urls: |n| one(format!("https://pub.dev/api/packages/{n}")),
        page: |n| format!("https://pub.dev/packages/{n}"),
        judge: Judge::Status(FREE),
    },
    Reg {
        name: "Hackage",
        urls: |n| one(format!("https://hackage.haskell.org/package/{n}")),
        page: |n| format!("https://hackage.haskell.org/package/{n}"),
        judge: Judge::Status(FREE),
    },
    Reg {
        name: "CocoaPods",
        urls: |n| one(format!("https://trunk.cocoapods.org/api/v1/pods/{n}")),
        page: |n| format!("https://cocoapods.org/pods/{n}"),
        judge: Judge::Status(FREE),
    },
    Reg {
        name: "opam",
        urls: |n| one(format!("https://opam.ocaml.org/packages/{n}/")),
        page: |n| format!("https://opam.ocaml.org/packages/{n}/"),
        judge: Judge::Status(FREE),
    },
    Reg {
        name: "Julia General",
        urls: |n| {
            let f = n
                .chars()
                .next()
                .map(|c| c.to_ascii_uppercase())
                .unwrap_or('X');
            one(format!("https://raw.githubusercontent.com/JuliaRegistries/General/master/{f}/{n}/Package.toml"))
        },
        page: |n| format!("https://juliahub.com/ui/Packages/General/{n}"),
        judge: Judge::Status(FREE),
    },
    Reg {
        name: "CTAN",
        urls: |n| one(format!("https://ctan.org/json/2.0/pkg/{n}")),
        page: |n| format!("https://ctan.org/pkg/{n}"),
        judge: Judge::Status(FREE),
    },
    Reg {
        name: "conda-forge",
        urls: |n| one(format!("https://api.anaconda.org/package/conda-forge/{n}")),
        page: |n| format!("https://anaconda.org/conda-forge/{n}"),
        judge: Judge::Status(FREE),
    },
    Reg {
        name: "Homebrew formula",
        urls: |n| one(format!("https://formulae.brew.sh/api/formula/{n}.json")),
        page: |n| format!("https://formulae.brew.sh/formula/{n}"),
        judge: Judge::Status(FREE),
    },
    Reg {
        name: "Homebrew cask",
        urls: |n| one(format!("https://formulae.brew.sh/api/cask/{n}.json")),
        page: |n| format!("https://formulae.brew.sh/cask/{n}"),
        judge: Judge::Status(FREE),
    },
    // source and binary packages alike (ripgrep is built from the source package rust-ripgrep)
    Reg {
        name: "Debian",
        urls: |n| {
            one(format!(
                "https://api.ftp-master.debian.org/madison?package={n}&f=json"
            ))
        },
        page: |n| format!("https://packages.debian.org/search?keywords={n}"),
        judge: Judge::Body(|b| b.trim() != "[]" && b.trim_start().starts_with("[{")),
    },
    // a source package, or a binary package built from another source (mdapi answers 400 for none)
    Reg {
        name: "Fedora",
        urls: |n| {
            vec![
                format!("https://src.fedoraproject.org/api/0/rpms/{n}"),
                format!("https://mdapi.fedoraproject.org/rawhide/pkg/{n}"),
            ]
        },
        page: |n| format!("https://packages.fedoraproject.org/search?query={n}"),
        judge: Judge::Status(&[400, 404, 410]),
    },
    Reg {
        name: "Arch",
        urls: |n| {
            one(format!(
                "https://archlinux.org/packages/search/json/?name={n}"
            ))
        },
        page: |n| format!("https://archlinux.org/packages/?name={n}"),
        judge: Judge::Body(|b| !b.contains("\"results\": []")),
    },
    Reg {
        name: "AUR",
        urls: |n| one(format!("https://aur.archlinux.org/rpc/v5/info?arg[]={n}")),
        page: |n| format!("https://aur.archlinux.org/packages/{n}"),
        judge: Judge::Body(|b| !b.contains("\"resultcount\":0")),
    },
    Reg {
        name: "Alpine",
        urls: |n| {
            one(format!(
                "https://pkgs.alpinelinux.org/packages?name={n}&branch=edge"
            ))
        },
        page: |n| format!("https://pkgs.alpinelinux.org/packages?name={n}"),
        judge: Judge::Body(|b| b.contains("<td class=\"package\"")),
    },
    Reg {
        name: "Nixpkgs",
        urls: |n| {
            let l = n.to_lowercase();
            let p: String = l.chars().take(2).collect();
            one(format!("https://raw.githubusercontent.com/NixOS/nixpkgs/master/pkgs/by-name/{p}/{l}/package.nix"))
        },
        page: |n| format!("https://search.nixos.org/packages?query={n}"),
        judge: Judge::Status(FREE),
    },
    Reg {
        name: "Wolfi",
        urls: |n| {
            one(format!(
                "https://raw.githubusercontent.com/wolfi-dev/os/main/{n}.yaml"
            ))
        },
        page: |n| format!("https://github.com/wolfi-dev/os/blob/main/{n}.yaml"),
        judge: Judge::Status(FREE),
    },
    Reg {
        name: "Snap Store",
        urls: |n| one(format!("https://api.snapcraft.io/v2/snaps/info/{n}")),
        page: |n| format!("https://snapcraft.io/{n}"),
        judge: Judge::Status(FREE),
    },
    Reg {
        name: "Scoop (main)",
        urls: |n| {
            one(format!(
                "https://raw.githubusercontent.com/ScoopInstaller/Main/master/bucket/{n}.json"
            ))
        },
        page: |n| format!("https://scoop.sh/#/apps?q={n}"),
        judge: Judge::Status(FREE),
    },
    Reg {
        name: "Chocolatey",
        urls: |n| {
            one(format!(
                "https://community.chocolatey.org/api/v2/Packages()?$filter=Id%20eq%20'{n}'&$top=1"
            ))
        },
        page: |n| format!("https://community.chocolatey.org/packages/{n}"),
        judge: Judge::Body(|b| b.contains("<entry>")),
    },
    Reg {
        name: "vcpkg",
        urls: |n| {
            one(format!(
                "https://raw.githubusercontent.com/microsoft/vcpkg/master/ports/{n}/vcpkg.json"
            ))
        },
        page: |n| format!("https://vcpkg.io/en/package/{n}"),
        judge: Judge::Status(FREE),
    },
    Reg {
        name: "Docker Hub (official)",
        urls: |n| {
            one(format!(
                "https://hub.docker.com/v2/repositories/library/{}/",
                n.to_lowercase()
            ))
        },
        page: |n| format!("https://hub.docker.com/_/{}", n.to_lowercase()),
        judge: Judge::Status(FREE),
    },
    Reg {
        name: "GitHub (user or org)",
        urls: |n| one(format!("https://api.github.com/users/{n}")),
        page: |n| format!("https://github.com/{n}"),
        judge: Judge::Status(FREE),
    },
];

/// A name every registry can take into a path: letters, digits, `.`, `-` and `_`, starting with a
/// letter or digit. Anything else is refused before any request is made.
pub fn valid(n: &str) -> bool {
    (1..=100).contains(&n.len())
        && n.chars().next().is_some_and(|c| c.is_ascii_alphanumeric())
        && n.chars()
            .all(|c| c.is_ascii_alphanumeric() || "._-".contains(c))
}

#[derive(Debug, Clone, PartialEq)]
pub enum Answer {
    Taken(String),
    Free,
    Unknown(String),
}

fn ask(agent: &ureq::Agent, r: &Reg, n: &str) -> Answer {
    let mut why = String::new();
    let mut free = 0;
    let urls = (r.urls)(n);
    for u in &urls {
        let res = agent
            .get(u)
            .header(
                "User-Agent",
                concat!(
                    "pacwiz/",
                    env!("CARGO_PKG_VERSION"),
                    " (https://pacwiz.crimlab.dev)"
                ),
            )
            .header("Snap-Device-Series", "16")
            .call();
        match res {
            Ok(mut resp) => {
                let code = resp.status().as_u16();
                match &r.judge {
                    Judge::Status(f) => match code {
                        200 => return Answer::Taken((r.page)(n)),
                        c if f.contains(&c) => free += 1,
                        c => why = format!("HTTP {c}"),
                    },
                    Judge::Body(taken) => {
                        if code != 200 {
                            why = format!("HTTP {code}");
                            continue;
                        }
                        match resp.body_mut().read_to_string() {
                            Ok(b) if taken(&b) => return Answer::Taken((r.page)(n)),
                            Ok(_) => free += 1,
                            Err(e) => why = e.to_string(),
                        }
                    }
                }
            }
            Err(e) => why = e.to_string(),
        }
    }
    if free == urls.len() {
        Answer::Free
    } else {
        Answer::Unknown(why)
    }
}

/// Every registry's answer for `name`, asked at once.
pub fn check(name: &str) -> Result<Vec<(&'static str, Answer)>, String> {
    if !valid(name) {
        return Err(format!(
            "{name:?} is not a name a registry takes (letters, digits, . - _)"
        ));
    }
    crate::tls();
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(15)))
        .http_status_as_error(false)
        .build()
        .into();
    let out = std::thread::scope(|s| {
        let hs: Vec<_> = REGS
            .iter()
            .map(|r| {
                let a = agent.clone();
                s.spawn(move || (r.name, ask(&a, r, name)))
            })
            .collect();
        hs.into_iter()
            .map(|h| {
                h.join()
                    .unwrap_or(("?", Answer::Unknown("thread failed".into())))
            })
            .collect()
    });
    Ok(out)
}

pub fn to_json(name: &str, a: &[(&str, Answer)]) -> Value {
    json!({
        "name": name,
        "registries": a.iter().map(|(r, x)| match x {
            Answer::Taken(p) => json!({"registry": r, "status": "taken", "page": p}),
            Answer::Free => json!({"registry": r, "status": "free"}),
            Answer::Unknown(w) => json!({"registry": r, "status": "unknown", "why": w}),
        }).collect::<Vec<_>>()
    })
}

pub fn report(name: &str, a: &[(&str, Answer)], secs: f64) -> String {
    let taken: Vec<_> = a
        .iter()
        .filter_map(|(r, x)| match x {
            Answer::Taken(p) => Some(format!("  {r:<22} {p}")),
            _ => None,
        })
        .collect();
    let free: Vec<_> = a
        .iter()
        .filter(|(_, x)| *x == Answer::Free)
        .map(|(r, _)| *r)
        .collect();
    let unk: Vec<_> = a
        .iter()
        .filter_map(|(r, x)| match x {
            Answer::Unknown(w) => Some(format!("  {r:<22} {w}")),
            _ => None,
        })
        .collect();
    let mut s = format!("{name}: {} registries asked in {secs:.1} s\n", a.len());
    s += &format!("\ntaken in {}:\n", taken.len());
    s += &if taken.is_empty() {
        "  none\n".into()
    } else {
        taken.join("\n") + "\n"
    };
    s += &format!("\nfree in {}: {}\n", free.len(), free.join(", "));
    if !unk.is_empty() {
        s += &format!(
            "\nno answer from {} (not counted as free):\n{}\n",
            unk.len(),
            unk.join("\n")
        );
    }
    s += "\nCase and separators: PyPI treats - _ . alike, crates.io - and _, and CRAN refuses a name that differs from a taken one only in case; check those spellings too.";
    s
}

/// `pacwiz name NAME... [--json]`
pub fn cli(args: &[String]) -> Result<String, String> {
    let json_out = args.iter().any(|a| a == "--json");
    let names: Vec<&String> = args.iter().filter(|a| !a.starts_with("--")).collect();
    if names.is_empty() {
        return Err(
            "pacwiz name NAME... [--json]: is a name free in every registry and distribution?"
                .into(),
        );
    }
    let mut out = vec![];
    let mut js = vec![];
    for n in names {
        let t = Instant::now();
        let a = check(n)?;
        if json_out {
            js.push(to_json(n, &a));
        } else {
            out.push(report(n, &a, t.elapsed().as_secs_f64()));
        }
    }
    Ok(if json_out {
        serde_json::to_string_pretty(&js).unwrap_or_default()
    } else {
        out.join("\n\n")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_plain_names_reach_a_url() {
        for ok in ["pacwiz", "py-thing", "a_b.c", "R2"] {
            assert!(valid(ok), "{ok}");
        }
        for bad in [
            "",
            "-x",
            "a/b",
            "a b",
            "x?y=1",
            "../etc",
            "ä",
            &"a".repeat(101),
        ] {
            assert!(!valid(bad), "{bad:?}");
        }
        assert!(check("a/b").is_err());
    }

    #[test]
    fn body_judges_read_real_answers() {
        let j = |name: &str| match &REGS.iter().find(|r| r.name == name).unwrap().judge {
            Judge::Body(f) => *f,
            Judge::Status(_) => panic!("{name} judges by status"),
        };
        // answers recorded from the registries for a taken name and for zqxwvplmtr
        assert!(j("AUR")(r#"{"resultcount":1,"results":[{"Name":"yay"}]}"#));
        assert!(!j("AUR")(
            r#"{"resultcount":0,"results":[],"type":"multiinfo","version":5}"#
        ));
        assert!(j("Arch")(
            r#"{"version": 2, "results": [{"pkgname": "curl"}]}"#
        ));
        assert!(!j("Arch")(
            r#"{"version": 2, "limit": 250, "valid": true, "results": [], "num_pages": 1}"#
        ));
        assert!(j("Debian")(
            r#"[{"ripgrep":{"oldoldstable":{"12.1.1-1+b1":{"component":"main"}}}}]"#
        ));
        assert!(!j("Debian")("[]"));
        assert!(j("Maven Central")(
            r#"{"response":{"numFound":3,"docs":[]}}"#
        ));
        assert!(!j("Maven Central")(
            r#"{"response":{"numFound":0,"docs":[]}}"#
        ));
        assert!(j("Packagist (vendor)")(
            r#"{"packageNames":["laravel/ai"]}"#
        ));
        assert!(!j("Packagist (vendor)")(r#"{"packageNames":[]}"#));
        assert!(j("r-universe")(
            r#"{ "results": [ { "Package": "ggplot2" } ] }"#
        ));
        assert!(!j("r-universe")(r#"{ "results": [], "query": {} }"#));
        assert!(j("Chocolatey")("<feed><entry><id>git</id></entry></feed>"));
        assert!(!j("Chocolatey")("<feed></feed>"));
        assert!(j("Alpine")(
            r#"<tr><td class="package"><a>curl</a></td></tr>"#
        ));
        assert!(!j("Alpine")("<table></table>"));
    }
}
