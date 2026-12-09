//! `pacwiz review [DIR]`: an R package's quality review, as rOpenSci and CRAN reviewers run it:
//! goodpractice (R CMD check, test coverage line by line, cyclomatic complexity, lintr's
//! linters, spelling, and its own advice), and, for a package that declares rOpenSci's
//! statistical software standards (`@srrstats` tags), srr's check that every standard is
//! addressed. The tools and the package's dependencies go into a library of pacwiz's own (the
//! `review` lab), never into yours.
//!
//! The package's own code runs (its tests, its examples), as you, as with `pacwiz run`: this is
//! for your own packages, which is why it is not one of the tools a model can call.

use crate::lab::{rpath, Lab};
use serde_json::json;
use std::path::Path;
use std::time::Duration;

/// R code printing, one per line, the packages to install: the review tools, kept current in
/// the review library itself (an old copy elsewhere is not used: srr 1.0 cannot read today's
/// standards), and the package's dependencies (Depends, Imports, LinkingTo, Suggests) missing.
fn need_code(dir: &str, cran: &str) -> String {
    format!(
        r#"d <- read.dcf(file.path({dir}, "DESCRIPTION"))
f <- intersect(c("Depends", "Imports", "LinkingTo", "Suggests"), colnames(d))
p <- trimws(unlist(strsplit(d[1, f], ",")))
p <- sub("[[:space:]]*\\(.*$", "", p)
base <- rownames(utils::installed.packages(priority = "base"))
p <- setdiff(p[nzchar(p)], c("R", base))
tools <- c("goodpractice", "srr")
own <- rownames(utils::installed.packages(lib.loc = .libPaths()[1]))
old <- tryCatch(rownames(utils::old.packages(lib.loc = .libPaths()[1], repos = {cran})),
                error = function(e) character())
# the tools straight into this library: the shared installer skips a package found in any
# library, and would leave an old srr of the user's in use
fresh <- setdiff(tools, setdiff(own, old))
if (length(fresh)) utils::install.packages(fresh, lib = .libPaths()[1], repos = {cran})
for (t in tools) message(t, " ", utils::packageVersion(t, lib.loc = .libPaths()[1]))
need <- setdiff(p, rownames(utils::installed.packages()))
if (length(need)) cat(unique(need), sep = "\n")
"#
    )
}

/// R code running the review: goodpractice's report, then srr's when there are srr tags. Writes
/// "gp\tCHECK" for each check not passed and "srr\tMESSAGE" for each standard srr finds missing.
fn review_code(dir: &str, out: &str) -> String {
    format!(
        r#"dir <- {dir}
g <- goodpractice::gp(dir)
r <- goodpractice::results(g)
failed <- r$check[!(r$passed %in% TRUE)]
print(g)
files <- list.files(file.path(dir, c("R", "tests", "inst", "vignettes")),
                    pattern = "\\.(R|r|Rmd|qmd)$", recursive = TRUE, full.names = TRUE)
tagged <- any(vapply(files, function(f) any(grepl("@srrstats", readLines(f, warn = FALSE),
                                                  fixed = TRUE)), NA))
srr <- character()
if (tagged) {{
  cat("\nsrr, rOpenSci's statistical software standards:\n")
  srr <- tryCatch(as.character(srr::srr_stats_pre_submit(dir, quiet = TRUE)),
                  error = function(e) paste("srr could not run:", conditionMessage(e)))
  if (length(srr)) writeLines(paste(" ", srr)) else cat("  every standard is addressed\n")
}}
# paste0() of a zero-length vector still gives one string: only when there is something
srr <- gsub("[\r\n\t]+", " ", srr)
writeLines(c(character(), if (tagged) "srr-tagged", if (length(failed)) paste0("gp\t", failed),
             if (length(srr)) paste0("srr\t", srr)), {out})
"#
    )
}

#[derive(Debug)]
pub struct Report {
    pub text: String,
    pub failed: Vec<String>,
    pub srr: bool,
    pub srr_missing: Vec<String>,
    pub lab: String,
}

pub fn review(dir: &Path) -> Result<Report, String> {
    if !dir.join("DESCRIPTION").is_file() {
        return Err(format!(
            "{}: not an R package (no DESCRIPTION); pacwiz review checks R packages",
            dir.display()
        ));
    }
    let dir = std::fs::canonicalize(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let d = rpath(&dir);
    // one library for every review, so the tools are installed once
    let mut lab = Lab::open(crate::lab::home().join("labs").join("review"), true)
        .map_err(|e| format!("the review lab: {e}"))?;
    lab.timeout = Duration::from_secs(3600);
    let cran = crate::lab::rq(&crate::lab::cran());
    let need = lab.run_r("need", &need_code(&d, &cran), &json!({ "package": dir }));
    if !need.ok() {
        return Err(format!("cannot read DESCRIPTION: {}", need.stderr.trim()));
    }
    let pkgs: Vec<String> = need
        .stdout
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(String::from)
        .collect();
    let mut text = String::new();
    if !pkgs.is_empty() {
        let o = lab.install(&pkgs);
        if !o.ok() {
            // a Suggests package from outside CRAN, say: the review can still run
            text += &format!(
                "not every dependency installed ({}); the review goes on\n\n",
                crate::lab::clip(o.stderr.trim(), 600)
            );
        }
    }
    let out_f = lab.dir.join("review.tsv");
    let _ = std::fs::remove_file(&out_f);
    let o = lab.run_r(
        "review",
        &review_code(&d, &rpath(&out_f)),
        &json!({ "package": dir }),
    );
    let res = std::fs::read_to_string(&out_f).map_err(|_| {
        format!(
            "the review did not finish: {}",
            crate::lab::clip(format!("{}\n{}", o.stdout, o.stderr).trim(), 2000)
        )
    })?;
    text += o.stdout.trim_end();
    let field = |k: &str| -> Vec<String> {
        res.lines()
            .filter_map(|l| l.strip_prefix(k))
            .map(String::from)
            .collect()
    };
    Ok(Report {
        text,
        failed: field("gp\t"),
        srr: res.lines().any(|l| l == "srr-tagged"),
        srr_missing: field("srr\t"),
        lab: lab.id(),
    })
}

/// `pacwiz review [DIR] [--json]`; the bool is true when something is to be fixed.
pub fn cli(args: &[String]) -> Result<(String, bool), String> {
    let json = args.iter().any(|a| a == "--json");
    let dir = args
        .iter()
        .find(|a| !a.starts_with("--"))
        .map(String::as_str)
        .unwrap_or(".");
    let r = review(Path::new(dir))?;
    let bad = !r.failed.is_empty() || !r.srr_missing.is_empty();
    if json {
        let v = json!({"goodpractice_failed": r.failed, "srr": r.srr, "srr_missing": r.srr_missing, "lab": r.lab, "report": r.text});
        return Ok((serde_json::to_string_pretty(&v).unwrap_or_default(), bad));
    }
    let mut s = r.text;
    s += &if r.failed.is_empty() {
        "\n\ngoodpractice: every check passed".to_string()
    } else {
        format!(
            "\n\ngoodpractice: {} to fix: {}",
            r.failed.len(),
            r.failed.join(", ")
        )
    };
    if r.srr {
        s += &if r.srr_missing.is_empty() {
            "\nsrr: every standard addressed".to_string()
        } else {
            format!("\nsrr: {} standards to address", r.srr_missing.len())
        };
    } else {
        s += "\nsrr: no @srrstats tags, so not a package under rOpenSci's statistical standards";
    }
    Ok((s, bad))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn not_a_package_is_refused_before_any_r() {
        let d = std::env::temp_dir();
        assert!(review(&d.join("no-such-pkg-pacwiz"))
            .unwrap_err()
            .contains("not an R package"));
    }

    #[test]
    fn the_r_code_quotes_the_folder() {
        let c = need_code(
            &crate::lab::rq("/a b/it's"),
            "\"https://cloud.r-project.org\"",
        );
        assert!(c.contains(r#"file.path("/a b/it's", "DESCRIPTION")"#));
        assert!(review_code("\"/p\"", "\"/o\"").contains("goodpractice::gp(dir)"));
    }
}
