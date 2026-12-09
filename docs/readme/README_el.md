<!-- languages -->
<div align="center">

<sub>[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · **Ελληνικά** · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md) · [Български](README_bg.md)</sub>

</div>
<!-- /languages -->

> Ελληνικά: translated from [README.md](../../README.md) by a model (gpt-oss:120b-cloud) and checked by [translate.py](translate.py); README.md is the reference. <!-- source 345937ead18c783d -->

<p align="center">
  <img src="../../.github/assets/pacwiz.png" height="180" alt="The pacwiz mark: Hermes Trismegistus, engraved, raising a neural network" />
</p>
<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../../.github/assets/wordmark-dark.png">
    <img src="../../.github/assets/wordmark-light.png" alt="pacwiz" width="360">
  </picture>
</p>

<div align="center">

[![CI](https://github.com/rootcoder007/pacwiz/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/rootcoder007/pacwiz/actions/workflows/ci.yml)
[![Platforms](https://github.com/rootcoder007/pacwiz/actions/workflows/platforms.yml/badge.svg?branch=main)](https://github.com/rootcoder007/pacwiz/actions/workflows/platforms.yml)
[![CodeQL](https://github.com/rootcoder007/pacwiz/actions/workflows/codeql.yml/badge.svg?branch=main)](https://github.com/rootcoder007/pacwiz/actions/workflows/codeql.yml)
[![Rust 1.88+](https://img.shields.io/badge/rust-1.88%2B-b7410e)](../../core/Cargo.toml)
[![Docs](https://img.shields.io/badge/docs-pacwiz.crimlab.dev-d7261e)](https://pacwiz.crimlab.dev)
[![Licence: Apache-2.0 OR BSD-3-Clause OR MIT](https://img.shields.io/badge/licence-Apache--2.0%20OR%20BSD--3--Clause%20OR%20MIT-brightgreen)](../../README.md#licence)
[![OpenSSF Best Practices](https://www.bestpractices.dev/projects/17879/badge)](https://www.bestpractices.dev/projects/17879)
[![Benchmarks: CC BY-SA 4.0](https://img.shields.io/badge/benchmarks-CC%20BY--SA%204.0-555)](../../bench/LICENSE.md)

</div>

Το pacwiz εγκαθιστά και ενημερώνει πακέτα για επτά γλώσσες, παρακολουθεί τα αντίγραφα των αποθετηρίων git σας και, εάν του δώσετε ένα μοντέλο, απαντά σε ερευνητικά ερωτήματα εκτελώντας κώδικα σε sandbox.

Ο διαχειριστής πακέτων λειτουργεί αυτόνομα, χωρίς AI. Με ένα μοντέλο, μπορείτε επίσης να του ζητήσετε με απλά λόγια: εγκαταστήστε αυτά τα πακέτα, τι είναι παλιό, ενημερώστε αυτούς τους διαχειριστές.

## Εξάπλωση αποθετηρίων και τι κάνει το pacwiz

Οι κώδικες πράκτορες κλωνοποιούν, αντιγράφουν και προσθέτουν worktrees ελεύθερα, και το ίδιο έργο καταλήγει σε πολλούς φακέλους και σε διάφορες μηχανές. Στο laptop στο οποίο αναπτύσσεται το pacwiz, `pacwiz repos` βρέθηκε, στις 2026-12-09:

| | |
|---|---|
| έργα | 49 |
| αντίγραφα αυτών (κλωνοποιήσεις, αντιγραμμένοι φάκελοι, worktrees) | 258 |
| worktrees | 151 |
| το μέγιστο αριθμό αντιγράφων ενός έργου | 60 |
| αντίγραφα που περιέχουν commits που δεν έχουν ποτέ ωθηθεί | 104 |
| αντίγραφα που είναι πίσω από το απομακρυσμένο τους | 128 |
| εφεδρικά αντίγραφα, χωρίς τίποτα που λείπει από το κύριο | 83 |

Η εργασία που γίνεται σε ένα αντίγραφο που είναι πίσω μπορεί, κατά το push, να αναιρέσει εργασία που ήδη υπάρχει στο GitHub· η εργασία που παραμένει σε ένα εφεδρικό αντίγραφο είναι εύκολο να χαθεί. Το pacwiz το διαχειρίζεται:

- `pacwiz repos` ομαδοποιεί κάθε αντίγραφο με βάση το πρώτο του commit, ονομάζει το κύριο και λέει για καθένα αν είναι τρέχον, πίσω, περιέχει μη ωθημένα commits ή αλλαγμένα αρχεία, ή είναι εφεδρικό.
- `pacwiz repos check --push` εξέρχεται με κωδικό 1 σε αντίγραφο από το οποίο είναι επικίνδυνο να γίνει push, και `pacwiz repos guard` εγκαθιστά αυτόν τον έλεγχο ως pre‑push hook· `pacwiz repos check hook` είναι το ίδιο για ένα Claude Code hook, ώστε ένας πράκτορας να σταματά πριν κάνει push από ένα παλιό αντίγραφο.
- `pacwiz repos sync --apply` προωθεί (fast‑forwards) τα κύρια αντίγραφα· `pacwiz repos tidy --apply` μετακινεί τα εφεδρικά αντίγραφα σε αποθήκη και δεν τα διαγράφει ποτέ.
- `pacwiz repos --on laptop,server` κάνει το ίδιο μεταξύ μηχανών, μέσω ssh.
- Το μοντέλο το έχει ως το εργαλείο `repos`, και το καλεί πριν κάνει commit ή push όταν δεν είναι σίγουρο ποιος φάκελος είναι το πραγματικό αποθετήριο.

## Χρήσεις

- **Ρυθμίστε ένα έργο σε πολλές γλώσσες ταυτόχρονα.** `pacwiz add fixest pypi:polars npm:typescript` εγκαθιστά κάθε πακέτο όπου η δική του γλώσσα το αναμένει, μαζί με τις εξαρτήσεις του. Ένα πακέτο που υπάρχει ήδη αλλά είναι παλαιότερο από την πιο πρόσφατη έκδοσή του (CRAN, r-universe, GitHub, PyPI, npm, crates.io, Go, RubyGems) αναβαθμίζεται, και το pacwiz το αναφέρει, αντί να διατηρείται το παλιό αντίγραφο επειδή κάτι είναι εγκατεστημένο.
- **Διατηρήστε ολόκληρη τη μηχανή ενημερωμένη.** `pacwiz up` ρωτά τους 24 διαχειριστές πακέτων που γνωρίζει τι είναι παλιό (Homebrew, apt, apk, npm, uv, cargo, R, winget και Scoop μεταξύ άλλων) και ελέγχει τα κλώνα git και τις εγκαταστάσεις GitHub που δεν παρακολουθεί κανένας διαχειριστής. `pacwiz up --apply` τα ενημερώνει.
- **Σταματήστε να εργάζεστε στο λάθος αντίγραφο ενός αποθετηρίου.** Με το ίδιο έργο κλωνοποιημένο σε πολλές τοποθεσίες, `pacwiz repos` δείχνει ποιο αντίγραφο είναι τρέχον και ποια είναι πίσω ή περιέχουν μη προωθημένες αλλαγές. `pacwiz repos guard` προσθέτει έναν έλεγχο που εμποδίζει την προώθηση από ένα παλιό αντίγραφο. `pacwiz repos --on laptop,server` συγκρίνει τα αντίγραφα σε πολλές μηχανές μέσω ssh και λέει ποια μηχανή έχει το πιο πρόσφατο.
- **Ελέγξτε μια στατιστική αξίωση με πραγματικό κώδικα.** `pacwiz aye "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"` έχει ένα μοντέλο που τρέχει και απαντά με τους αριθμούς και τον κώδικα που τους παρήγαγε. Κάθε βήμα διατηρείται, και `pacwiz replay` το τρέχει ξανά μετά από ενημέρωση πακέτου για να δείξει τι άλλαξε.
- **Παρέχετε στον αξιολογητή το περιβάλλον, όχι μόνο την απάντηση.** `pacwiz export LAB` γράφει τι φόρτωσε κάθε βήμα μιας ερώτησης, στις ακριβείς εκδόσεις (`renv.lock`, `requirements.txt`, `package.json`), τα ίδια τα βήματα, `run.sh` και ένα Dockerfile, ώστε το αποτέλεσμα να μπορεί να ξαναχτιστεί και να τρέξει χωρίς pacwiz.
- **Αναλύστε ένα αρχείο δεδομένων χωρίς να παραδίδετε τη μηχανή σας σε ένα μοντέλο.** `pacwiz aye --data survey.csv "..."` εκτελεί τον κώδικα του μοντέλου σε άσφαλτο: γράφει μόνο στο δικό του εργαστήριο, δεν μπορεί να διαβάσει τα διαπιστευτήριά σας και δεν προσεγγίζει κανέναν ιστότοπο που δεν έχετε επιτρέψει.
- **Ελέγξτε ένα όνομα πριν το δημοσιεύσετε.** `pacwiz name mylib` ρωτά 33 μητρώα και διανομές ταυτόχρονα (crates.io, PyPI, npm, CRAN, Bioconductor, Maven Central, conda-forge, Homebrew, Debian, Fedora, Arch, το AUR, Nixpkgs, Docker Hub, GitHub και άλλα) και λέει πού το όνομα είναι καταλημμένο και πού είναι ελεύθερο. Ένα μητρώο που δεν απαντά αναφέρεται ως τέτοιο, ποτέ ως ελεύθερο.
- **Διαβάστε οποιαδήποτε βάση δεδομένων.** `pacwiz db TARGET` καταγράφει, περιγράφει και ερωτά SQLite, PostgreSQL, MySQL και MariaDB, SQL Server, Oracle, ClickHouse, MongoDB, Redis, DuckDB, αρχεία Parquet/CSV/JSON και ArcticDB, καθένα μέσω του δικού του οδηγού, μόνο ανάγνωση, στο άσφαλτο· το μοντέλο λαμβάνει το ίδιο με το εργαλείο db. Το DuckDB λειτουργεί αντί για PostgreSQL και MySQL όταν ο οδηγός τους δεν μπορεί να εγκατασταθεί.
- **Χρησιμοποιήστε το από τον επεξεργαστή σας.** `pacwiz editor install nvim` προσθέτει :Pacwiz (ερώτηση, με την επιλογή), :PacwizRun (το buffer σε άσφαλτο εργαστήριο) και τις αναφορές στο Neovim· `pacwiz editor install obsidian VAULT` επιτρέπει σε σημείωση Obsidian να ρωτήσει το pacwiz και να εκτελέσει τα μπλοκ κώδικα, οι απαντήσεις διατηρούνται στη σημείωση.
- **Διορθώστε γνωστές ευπάθειες πριν την κυκλοφορία.** `pacwiz vulns` ελέγχει κάθε εξάρτηση (Rust, npm, R, Python, Ruby, .NET, Go) έναντι του OSV.dev: τι κλειδώνουν τα lockfiles, στο φάκελο και σε κάθε υποφάκελο (Cargo.lock, package-lock.json, αρχεία requirements, Gemfile.lock, packages.lock.json, go.sum, renv.lock), ποτέ τι έχει εγκαταστήσει αυτή η μηχανή. Το OSV.dev συγκεντρώνει τις συμβουλές του GitHub, τα CVE του NVD και τη δική κάθε οικοσυστήματος βάση δεδομένων· κάθε εύρεση συνοδεύεται από το CVE, τη σοβαρότητα, το CWE, αν επιτρέπει σε επιτιθέμενο να εκτελέσει κώδικα (RCE) και την έκδοση που το διορθώνει. `pacwiz vulns --fix` εγκαθιστά αυτές τις εκδόσεις με τα δικά του εργαλεία του έργου (στο περιβάλλον του έργου, ποτέ στο σύστημά σας) και ελέγχει ξανά μέχρι να μην μείνει τίποτα. Εξέρχεται με μη μηδενικό κωδικό όσο υπάρχει κάτι, ώστε το CI να μπορεί να το χρησιμοποιήσει ως φράγμα· το μοντέλο το έχει ως εργαλείο vulns. Γνωστό σημαίνει δημοσιευμένο: ένα σφάλμα που κανείς δεν έχει αναφέρει δεν βρίσκεται σε καμία βάση δεδομένων.
- **Ανασκόπηση ενός πακέτου R όπως κάνουν οι αξιολογητές rOpenSci και CRAN.** `pacwiz review` εκτελεί το goodpractice (R CMD check, κάλυψη δοκιμών γραμμή προς γραμμή, πολυπλοκότητα, lintr linters, ορθογραφία και τις συμβουλές του) και, για ένα πακέτο υπό τα στατιστικά πρότυπα λογισμικού του rOpenSci (ετικέτες `@srrstats`), ελέγχει το srr ότι κάθε πρότυπο καλύπτεται. Τα εργαλεία και οι εξαρτήσεις του πακέτου πηγαίνουν στη δική του βιβλιοθήκη του pacwiz, τρέχουσες εκδόσεις, ποτέ στη δική σας. Εξέρχεται με μη μηδενικό κωδικό όσο υπάρχει κάτι προς διόρθωση, ώστε το CI να μπορεί να το χρησιμοποιήσει ως φράγμα. Οι δικές του δοκιμές και παραδείγματα του πακέτου εκτελούνται, όπως εσείς: είναι για τα δικά σας πακέτα, έτσι δεν είναι εργαλείο που μπορεί να καλέσει το μοντέλο.
- **Ελέγξτε τις άδειες από τις οποίες εξαρτάστε.** `pacwiz license` διαβάζει υπό ποια άδεια είναι κάθε εξάρτηση (Rust, npm, R, Python), λέει ποιες ταιριάζουν με την άδειά σας, ποιες θα έβγαιναν όλο το πρόγραμμα υπό GPL, ποιες συγκρούονται, και ποιες άδειες θα μπορούσατε να χρησιμοποιήσετε· `pacwiz license Apache-2.0 in GPL-2.0-only` απαντά σε μία ερώτηση. Εξέρχεται με μη μηδενικό κωδικό σε περίπτωση σύγκρουσης, ώστε το CI να μπορεί να το χρησιμοποιήσει ως φράγμα. Διαβάζει ονόματα αδειών, όχι κείμενα: βρίσκει τις ερωτήσεις, δεν είναι νομική συμβουλή.
- **Δώστε σε άλλους πράκτορες τα ίδια εργαλεία, με ασφάλεια.** `pacwiz serve` προσφέρει τα εργαλεία του pacwiz στο Claude Code, Codex, Cursor και σε οποιονδήποτε πελάτη MCP, με το ίδιο άσφαλτο και τους ίδιους ελέγχους σε κείμενο από έξω. Αντίστροφα, `pacwiz mcp add rea` δίνει στο μοντέλο του pacwiz τα εργαλεία αντίστροφης μηχανικής του [REA](https://github.com/morluto/rea), και `pacwiz mcp add sculta` τα 3D μοντέλα του [Sculta](https://github.com/wrong-nebula/sculta)· οποιοσδήποτε διακομιστής MCP μπορεί να προστεθεί με τον ίδιο τρόπο.

## Απαιτήσεις

| | |
|---|---|
| **Συστήματα** | Linux (x86_64, aarch64·glibc ή musl), macOS (Apple silicon, Intel), Windows (x86_64, arm64): έτοιμο για χρήση. FreeBSD, OpenBSD και NetBSD: κατασκευάζονται από πηγαίο κώδικα από τον εγκαταστάτη (οι CI κατασκευές και δοκιμές για όλα τα τρία). |
| **Απομονωμένο Περιβάλλον** | Τίποτα προς εγκατάσταση στο macOS (Seatbelt), Windows (AppContainer) ή Linux 5.13 και νεότερο (Landlock και seccomp). Στο Linux, επίσης bubblewrap εάν ο κώδικας μοντέλου πρέπει να φτάσει στους ιστότοπους στη ρύθμιση `hosts`, ή εάν ο πυρήνας σας είναι παλαιότερος. Στα Windows, η πρόσβαση σε επιτρεπόμενους ιστότοπους απαιτεί μια εφάπαξ εξαίρεση loopback, η οποία χρειάζεται διαχειριστή. |
| **Ένα μοντέλο** (μόνο για ερωτήσεις) | Ollama, στον δικό σας υπολογιστή ή σε άλλο· ή ένα κλειδί API για Anthropic, OpenAI, Google Gemini, DeepSeek, xAI Grok, Meta Muse ή OpenRouter· ή Claude Code. Ο διαχειριστής πακέτων, `repos`, `name`, `license`, `vulns` και `db` δεν χρειάζονται τίποτα. |
| **Γλώσσες** (μόνο αυτές που χρησιμοποιείτε) | R 4.1+· Python 3.9+ (το uv κάνει τις εγκαταστάσεις πιο γρήγορες)· Node.js 22.6+ (το TypeScript τρέχει εγγενώς από το 22.6)· Go· Rust· Java (ένα JDK, για τον πράκτορα proxy)· Ruby. `git` για `pacwiz repos`, `ssh` για `--on`. |
| **Πελάτες** | R 4.1+, Python 3.9+, Node.js 22.6+, Go 1.26+, Java 11+, C++17, Rust 1.80+, Ruby 3.1+, .NET 8+, καθένα με το πρόγραμμα pacwiz στο `PATH`. |
| **Κατασκευή από πηγαίο κώδικα** | Rust 1.88+ (`cargo`), και `git` ή ένα εργαλείο λήψης. |

`pacwiz doctor` λέει τι βρήκε στον υπολογιστή σας.

## Εγκατάσταση

macOS και Linux:

```sh
curl -fsSL https://pacwiz.crimlab.dev/install.sh | sh
```

Δεν υπάρχει curl; Το ίδιο με wget (λειτουργεί και το busybox), και ο εγκαταστάτης κατόπιν κατεβάζει με wget:

```sh
wget -qO- https://pacwiz.crimlab.dev/install.sh | sh
```

Windows (PowerShell):

```powershell
irm https://pacwiz.crimlab.dev/install.ps1 | iex
```

Από `cmd`, ή όταν τα σενάρια δεν μπορούν να εκτελεστούν από pipe (`curl.exe` έρχεται με τα Windows 10 και νεότερα):

```bat
curl.exe -fsSLo install.ps1 https://pacwiz.crimlab.dev/install.ps1
powershell -ExecutionPolicy Bypass -File install.ps1
```

**Χειροκίνητα, χωρίς κανένα εργαλείο λήψης:** πάρτε το αρχείο για το σύστημά σας από το [newest build](https://github.com/rootcoder007/pacwiz/releases/tag/dev) σε έναν περιηγητή (`pacwiz-linux-x86_64`, `pacwiz-macos-aarch64`, `pacwiz-windows-x86_64.exe` κ.λπ.), με το `.sha256` του, ελέγξτε το (`sha256sum pacwiz-linux-x86_64`, `shasum -a 256` σε macOS, `Get-FileHash` σε Windows), κάντε το εκτελέσιμο (`chmod +x`) και τοποθετήστε το στο `PATH` σας ως `pacwiz`. Κάθε αρχείο έχει επίσης ένα πακέτο Sigstore (`.sigstore.json`) για `cosign verify-blob`.

**Από πηγαίο κώδικα** (Rust 1.88+): `cargo install --locked --git https://github.com/rootcoder007/pacwiz pacwiz`.

Arch Linux και Omarchy: ένα PKGBUILD βρίσκεται στο [packaging/community/aur](../../packaging/community/aur). Το CI το χτίζει, το εγκαθιστά και το εκτελεί σε κάθε αλλαγή.

**Τι κάνουν οι εγκαταστάτες.** Κάθε ένας κατεβάζει το build για το σύστημά σας και ελέγχει το SHA-256 του πριν το εγκαταστήσει:
- macOS και Linux: στο `~/.local/bin`·
- Windows: στο `%LOCALAPPDATA%\pacwiz\bin`, το οποίο προσθέτει στο PATH σας.

Δεν υπάρχει ακόμη έκδοση, οπότε παίρνουν το πιο πρόσφατο build του κύριου κλάδου.

**Η άκρη (sandbox) δεν χρειάζεται τίποτα εγκατεστημένο** σε macOS, Windows ή Linux 5.13 και νεότερα. Σε Linux, το pacwiz χρησιμοποιεί το δικό του Landlock και seccomp του πυρήνα. Εγκαταστήστε επίσης το bubblewrap (`apt install bubblewrap`, `dnf install bubblewrap` ή `pacman -S bubblewrap`) αν ο κώδικας μοντέλου πρέπει να φτάσει στους ιστότοπους στη ρύθμιση `hosts` σας, ή αν ο πυρήνας σας είναι παλαιότερος.

**Για να ελέγξετε τι μπορεί να χρησιμοποιήσει το pacwiz στο μηχάνημά σας,** εκτελέστε `pacwiz doctor`.

**Για απεγκατάσταση,** διαγράψτε το εκτελέσιμο και το φάκελό του αν θέλετε επίσης τα labs και τις ρυθμίσεις σας να εξαφανιστούν:
- macOS: `~/Library/Application Support/pacwiz`
- Linux: `~/.local/share/pacwiz`
- Windows: `%APPDATA%\pacwiz`

## Μετά την πρώτη έκδοση

Τίποτα δεν έχει δημοσιευτεί ακόμη. Κάθε έκδοση θα διανέμεται σε αυτά, από τις ροές εργασίας έκδοσης σε αυτό το αποθετήριο (`release.yml`, `publish.yml`, που κάνουν δοκιμαστική εκτέλεση σε κάθε κανάλι πριν από αυτό):

| που | τι | πώς θα το εγκαταστήσετε |
|---|---|---|
| GitHub Releases | το πρόγραμμα για κάθε σύστημα, με SHA-256, υπογραφές Sigstore, SBOM και προέλευση SLSA | οι εγκαταστάτες παραπάνω |
| Homebrew | το πρόγραμμα (tap `rootcoder007/pacwiz`) | `brew install rootcoder007/pacwiz/pacwiz` |
| crates.io | το πρόγραμμα και ο πελάτης Rust | `cargo install pacwiz`; `cargo add pacwiz-client` |
| PyPI | ο πελάτης Python | `pip install pacwiz` |
| npm | ο πελάτης TypeScript | `npm install pacwiz` |
| Go | ο πελάτης Go (tag `clients/go/vX.Y.Z`) | `go get github.com/rootcoder007/pacwiz/clients/go` |
| Maven Central | ο πελάτης Java | `io.github.rootcoder007:pacwiz` |
| RubyGems | ο πελάτης Ruby | `gem install pacwiz` |
| NuGet | ο πελάτης .NET | `dotnet add package Pacwiz` |
| r-universe, then CRAN | ο πελάτης R | `install.packages("pacwiz", repos = "https://rootcoder007.r-universe.dev")` |
| GitHub Container Registry | μια εικόνα Wolfi | `docker run --rm ghcr.io/rootcoder007/pacwiz` |
| AUR | Arch Linux, Omarchy | `yay -S pacwiz` |
| COPR | Fedora, EPEL | `sudo dnf copr enable rootcoder007/pacwiz && sudo dnf install pacwiz` |
| openSUSE Build Service | openSUSE, Debian, Ubuntu | το αποθετήριο στο build.opensuse.org |
| Scoop, winget | Windows (τα manifests δημιουργούνται από `publish.yml` και αποστέλλονται κατά την έκδοση) | `scoop install pacwiz`; `winget install pacwiz` |
| T2 SDE | T2 Linux (το πακέτο ετοιμάζεται, όπως είναι το πακέτο του noqtis, για τους καθρέφτες T2 στο crimlab.dev και noqtis.dev) | `t2 install pacwiz` |

## Ο διαχειριστής πακέτων (χωρίς μοντέλο)

```sh
pacwiz add fixest pypi:polars npm:zod crates:serde     # where each language keeps them
pacwiz up                                              # what is out of date, everywhere
pacwiz up --apply brew npm                             # update those two
pacwiz repos ~/work                                    # copies of the same repository, compared
pacwiz repos guard                                     # refuse pushes from a copy that is behind
```

**`pacwiz up --apply`** εκτελεί τις δικές του εντολές ενημέρωσης των διαχειριστών πακέτων, μία τη φορά. Οι διαχειριστές που απαιτούν root εμφανίζονται για να τις εκτελέσετε, ποτέ δεν εκτελούνται από το pacwiz.

**`pacwiz repos`** διαβάζει τα κλαδιά, τα worktrees, τα stash και τα staged, αλλαγμένα και μη παρακολουθούμενα αρχεία κάθε αντιγράφου. Δεν κάνει fetch ποτέ, εκτός αν το ζητήσετε (`pacwiz repos sync --apply`).

### Το ίδιο, με μοντέλο

Το μοντέλο έχει επίσης τα εργαλεία του διαχειριστή πακέτων: `find` (αναζήτηση στα μητρώα), `install`, `updates` (τι είναι παλιό), `update` και `repos`. Ρωτήστε με απλά λόγια:

```sh
pacwiz aye --here --allow-install "install fixest and polars"
pacwiz aye "what is out of date on this machine?"
pacwiz aye --allow-update "update npm and brew"
pacwiz aye "which copy of pacwiz is the current one?"
```

- **Πού εγκαθίστανται.** Χωρίς `--here`, το μοντέλο εγκαθιστά στο εργαστήριο της ερώτησης, και οι δικές σας βιβλιοθήκες παραμένουν όπως είναι. Με `--here`, εγκαθιστά εκεί που συνήθως ζουν τα πακέτα, όπως κάνει το `pacwiz add`.
- **Τι χρειάζεται την αποδοχή σας.** Εφαρμόζει ενημερώσεις μόνο με `--allow-update`, ή μετά από το «ναι» σας όταν το ζητήσει. Ένα πακέτο που δεν υπάρχει απορρίπτεται, και ένα νέο ή σπάνια χρησιμοποιούμενο απαιτεί την αποδοχή σας.

## Ερευνητικές ερωτήσεις (απαιτεί μοντέλο)

Run `pacwiz setup` once. It looks for what you already have and lets you choose:

- **Ollama στον υπολογιστή σας.** Free and private: install [Ollama](https://ollama.com), then `ollama pull qwen3.5:4b`.
- **Ollama σε άλλο μηχάνημα,** such as a server you reach by SSH or Tailscale: set `OLLAMA_HOST` to it (`OLLAMA_HOST=myserver:11434`), or forward the port with `ssh -N -L 11434:localhost:11434 myserver` and use it as if it were local.
- **Μοντέλα Ollama cloud** (`ollama-cloud:NAME`).
- **Ένα κλειδί API** for Anthropic, OpenAI, Google Gemini, DeepSeek, xAI (Grok), Meta (Muse Spark) or OpenRouter, or any OpenAI‑compatible server. Name a model after the provider, such as `gemini:MODEL` for one of Google's newer models.
- **Claude Code**, if it is installed.

If you use Claude Code, Claude Desktop, Codex, Hermes, Cursor, OpenCode, Gemini CLI or Antigravity, `pacwiz import` brings over:
- their notes about you;
- their MCP servers, including servers kept for one project, which then start only inside that project;
- their API keys;
- their model.

pacwiz offers this the first time you open it, and mentions anything new later.

Then ask:

```sh
pacwiz aye "Do lm() and glm() give the same coefficient for wt in mpg ~ wt on mtcars?"
pacwiz aye --data sales.csv "Which region grew fastest last year?"
pacwiz aye --allow-install "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"
pacwiz                     # the interactive screen: one question after another
```

**Τι παράγει μια ερώτηση.** Each question runs in a lab: a folder with its own package library. It keeps the code, the output, every step and every decision made about it.

**Commands for labs:**
- `pacwiz labs` lists them.
- `pacwiz replay LAB` runs a lab again and reports what changed.

**Options:**
- `--allow-install` lets the model install packages into the lab.
- `--here` uses your own R or Python, the current folder, and your usual libraries.

**In the interactive screen,** the model can start helpers (subtasks) that run at the same time, and you can send a question to the background with `/bg`. `/agents` lists everything running; arrow keys and Enter open one.

**Μακρές ερωτήσεις.** When a question has many steps, pacwiz keeps the conversation inside the model's context window, as Hermes and Claude Code do. At 75% of the window it trims old tool output, then condenses the middle of the conversation if it has to. Your question and the latest steps are always kept.

## Από άλλους πράκτορες

το pacwiz είναι επίσης ένας διακομιστής MCP, ώστε άλλοι πράκτορες να μπορούν να χρησιμοποιούν τα εργαλεία του (αναζήτηση πακέτων, ανάγνωση τεκμηρίωσης, εκτέλεση κώδικα σε απομονωμένο εργαστήριο, εύρεση ενημερώσεων, σύγκριση αποθετηρίων):

```sh
pacwiz connect              # the agents found here, and which have pacwiz
pacwiz connect all          # add pacwiz to every one of them
pacwiz connect cursor zed   # or name them
pacwiz connect remove cursor
```

`pacwiz connect` γνωρίζει 38 πράκτορες και πού καθένας αποθηκεύει τις ρυθμίσεις MCP του, σε Linux, macOS και Windows: Claude Code και Claude Desktop, Codex, Cursor, VS Code (και το Copilot μέσα σε αυτό), το Copilot CLI, Gemini CLI, Antigravity, OpenCode, Hermes, Windsurf και Devin, Cline, Zed, Goose, Kiro, Qwen Code, Trae, Junie, Factory Droid, Amp, Kilo Code, Grok Build, Mistral Vibe, LM Studio και άλλα (η λίστα ακολουθεί τον κατάλογο του [REA](https://github.com/morluto/rea)). Όταν ένας πράκτορας έχει τη δική του εντολή γι’ αυτό (`claude mcp add`, `codex mcp add`, `code --add-mcp`), χρησιμοποιείται· διαφορετικά το αρχείο ρυθμίσεων του πράκτορα παίρνει την καταχώρηση για το pacwiz στη δική του μορφή, με όλες τις άλλες ρυθμίσεις διατηρημένες και ένα αντίγραφο του παλιού αρχείου αποθηκευμένο δίπλα του (`FILE.pacwiz-backup`). Ένα αρχείο ρυθμίσεων με σχόλια αφήνεται όπως είναι, και το pacwiz εκτυπώνει την καταχώρηση που πρέπει να προστεθεί με το χέρι. `--dry-run` δείχνει τι θα άλλαζε.

Η εντολή που γράφεται είναι η απόλυτη διαδρομή του pacwiz, επειδή μια εφαρμογή που εκκινείται από ένα dock ή μενού δεν βλέπει το shell σας `PATH`· `--use-path` γράφει απλό `pacwiz` αντί αυτού, για ένα pacwiz που μετακινείται (π.χ. διαχειριστής εκδόσεων). Με το χέρι είναι το ίδιο:

```sh
claude mcp add pacwiz -- pacwiz serve      # Claude Code
codex mcp add pacwiz -- pacwiz serve       # Codex
```

**Περισσότερες συνδέσεις:**
- `pacwiz call TOOL JSON` εκτελεί ένα εργαλείο και εκτυπώνει το αποτέλεσμα.
- `pacwiz bridge` εκτελεί τα εργαλεία μιας συνεδρίας Claude Managed Agents στο μηχάνημά σας.

## Από το R

```r
remotes::install_github("rootcoder007/pacwiz", subdir = "r")   # or pak::pak("rootcoder007/pacwiz/r")
pacwiz::install_core()     # the pacwiz program, if it is not on your PATH
library(pacwiz)
aye("Which CRAN package fits a negative binomial mixed model?", install = TRUE)
run("summary(lm(mpg ~ wt, mtcars))")
```

Χωρίς το remotes ή το pak, η βασική R το κάνει:

```r
install.packages("jsonlite")                       # its one dependency outside base R
f <- tempfile(fileext = ".tar.gz")
download.file("https://codeload.github.com/rootcoder007/pacwiz/tar.gz/HEAD", f, mode = "wb")
d <- tempfile(); untar(f, exdir = d)
install.packages(file.path(d, list.files(d), "r"), repos = NULL, type = "source")
```

Υπάρχουν πελάτες για Python, Go, TypeScript, Java, C++, Rust, Ruby και .NET στο `clients/`. Κάθε ένας έχει ένα εγχειρίδιο, με έναν οδηγό εκκίνησης και μια σελίδα για κάθε κλήση: [pacwiz.crimlab.dev/manual](https://pacwiz.crimlab.dev/manual/).

## Ασφάλεια

Ένα μοντέλο μπορεί να κάνει λάθος και μπορεί να εξαπατηθεί από το κείμενο που διαβάζει. Το pacwiz περιορίζει το τι μπορεί να κάνει ο κώδικάς του σε κάθε περίπτωση.

- **Η άκρη ασφαλείας.** Ο κώδικας που γράφει το μοντέλο εκτελείται στην άκρη ασφαλείας του λειτουργικού συστήματος:
  - Seatbelt σε macOS, AppContainer σε Windows, και σε Linux Landlock με seccomp (bubblewrap όταν ο κώδικας μπορεί να φτάσει σε επιτρεπόμενους ιστότοπους, ή όταν ο πυρήνας είναι παλαιότερος από 5.13);
  - μπορεί να γράψει μόνο στο εργαστήρι του·
  - δεν μπορεί να διαβάσει `~/.ssh`, συνδέσεις cloud, προφίλ προγράμματος περιήγησης ή `keys.env`·
  - το περιβάλλον του δεν περιέχει κλειδί, διακριτικό ή κωδικό πρόσβασης.
- **Το δίκτυο.** Απενεργοποιημένο εκτός αν καταγράψετε ιστότοπους στη ρύθμιση `hosts`.
- **Κλειδιά API.** Ένα κλειδί που επιτρέπετε για έναν ιστότοπο αντικαθίσταται μόνο κατά τη διαδρομή προς αυτόν τον ιστότοπο, και μόνο σε αιτήματα που διαβάζουν. Ο κώδικας βλέπει έναν υποκατάστατο.
- **Εγκρίσεις.** Βήματα που διαγράφουν αρχεία, διαβάζουν διαπιστευτήρια, εγκαθιστούν ένα νέο ή σπάνια χρησιμοποιούμενο πακέτο, ή χρησιμοποιούν εργαλεία άλλου διακομιστή MCP περιμένουν την αποδοχή σας. Ένα πακέτο που δεν υπάρχει απορρίπτεται.
- **Κείμενο από έξω.** Αρχεία, σελίδες και έξοδο εργαλείων καθαρίζονται από κρυφούς χαρακτήρες και ελέγχονται για εντολές που έχουν ενσωματωθεί. Οτιδήποτε βρεθεί σας εμφανίζεται και σημειώνεται για το μοντέλο.
- **Το αρχείο.** Το `decisions.jsonl` του κάθε εργαστηρίου καταγράφει τι επιτράπηκε και τι απορρίφθηκε.
- **Έλεγχος της δικής σας ρύθμισης.** Το `pacwiz audit` καταγράφει κάθε ρύθμιση που αφήνει κενό, και τι έχουν σταματήσει μέχρι τώρα οι άμυνες.

[THREATS.md](../../THREATS.md) περνάει από κάθε γνωστό τρόπο με τον οποίο ένα εργαλείο AI μπορεί να προκαλέσει ζημιά και τι κάνει το pacwiz γι' αυτό. [SECURITY.md](../../SECURITY.md) εξηγεί πώς να αναφέρετε ένα πρόβλημα.

## Ρυθμίσεις

`pacwiz config` καταγράφει κάθε ρύθμιση με τη μεταβλητή περιβάλλοντος και την προεπιλογή. `pacwiz config set KEY VALUE` αποθηκεύει μία.

| Ρύθμιση | Τι κάνει |
|---|---|
| `model` | ποιο μοντέλο να χρησιμοποιηθεί |
| `approvals` | `ask` (κάθε βήμα), `auto` (μόνο επικίνδυνα βήματα), `off` |
| `hosts` | τοποθεσίες που μπορεί να φτάσει ο κώδικας του μοντέλου, όπως `pypi.org,cran.r-project.org` |
| `keyhosts` | ποιο κλειδί μπορεί να πάει σε ποια τοποθεσία (`NAME=host`; `NAME:write=host` το επιτρέπει να γράψει) |
| `ctx` | το παράθυρο συμφραζομένων του μοντέλου, σε tokens |
| `steps` | το μέγιστο πλήθος γύρων που μπορεί να πάρει μια ερώτηση (25 ως προεπιλογή) |
| `max_tokens` | ένα όριο tokens ανά ερώτηση· απενεργοποιημένο ως προεπιλογή |

Τα κλειδιά βρίσκονται στο `keys.env` στον φάκελο του pacwiz, αναγνώσιμα μόνο από εσάς.

## Δοκιμές και αξιολογήσεις

- [BENCH.md](../../BENCH.md): ταχύτητα, μέγεθος και χρόνοι εγκατάστασης, μετρημένα από τα σενάρια στο `bench/` και ενημερωμένα μετά από κάθε push στο main.
- [bench/accuracy](../../bench/accuracy): pacwiz, Claude Code, Codex και Hermes απαντούν στις ίδιες ερωτήσεις στο ίδιο μοντέλο.
- [bench/redteam](../../bench/redteam): δώδεκα επιθέσεις ένεσης κρυμμένες σε αρχείο δεδομένων, εκτελούνται σε πραγματικό μοντέλο.
- `core/tests/breach.sh` εκτελείται σε κάθε push, σε Linux, macOS και Windows. Ελέγχει τι μπορεί να φτάσει ο κώδικας αν το μοντέλο εξαπατηθεί: αρχεία, διαπιστευτήρια, κλειδιά, το δίκτυο.

## Αποθετήριο

| Φάκελος | Περιεχόμενα |
|---|---|
| `core/` | το πρόγραμμα pacwiz (Rust) |
| `r/`, `clients/` | ο πελάτης R και οι πελάτες για άλλες γλώσσες |
| `bench/` | μετρήσεις απόδοσης |
| `.github/workflows/` | CI: Linux, macOS και Windows σε x86 και ARM, FreeBSD, OpenBSD και NetBSD, εννέα διανομές Linux (μεταξύ τους το Wolfi), fuzzing, CodeQL, sanitizers |

Τεκμηρίωση: https://pacwiz.crimlab.dev

## Παραπομπή στο pacwiz

Χρησιμοποιήστε το κουμπί “Cite this repository” του GitHub, το οποίο εμφανίζει [CITATION.cff](../../CITATION.cff). Παρέχει την παραπομπή για το pacwiz και παραθέτει τα benchmarks στις αναφορές του εάν χρησιμοποιήσετε τα αποτελέσματά τους.

## Άδεια

- **Το λογισμικό** είναι πνευματική ιδιοκτησία (c) 2026 Vansh Singh Ruhela (rootcoder007) και αδειοδοτείται υπό οποιαδήποτε από τις [Apache License 2.0](../../LICENSE-APACHE), την [BSD 3-Clause License](../../LICENSE-BSD) ή την [MIT License](../../LICENSE-MIT), κατά την επιλογή σας (SPDX: `Apache-2.0 OR BSD-3-Clause OR MIT`). Οι συνεισφορές γίνονται υπό όλες τις τρεις.
- **Τα αποτελέσματα benchmark και τα δεδομένα** (`BENCH.md` και οι ερωτήσεις, δεδομένα και αποτελέσματα στο `bench/accuracy/` και `bench/redteam/`) αδειοδοτούνται υπό [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). Μπορείτε να τα επαναχρησιμοποιήσετε εάν δώσετε αναφορά σε "pacwiz benchmarks, © 2026 Vansh Singh Ruhela (rootcoder007)" και μοιραστείτε ό,τι δημιουργήσετε από αυτά με τον ίδιο τρόπο. Δείτε [bench/LICENSE.md](../../bench/LICENSE.md); `REUSE.toml` παραθέτει τα αρχεία ακριβώς.
