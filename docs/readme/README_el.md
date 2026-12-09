<!-- languages -->
<div align="center">

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · **Ελληνικά** · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md) · [Български](README_bg.md)

</div>
<!-- /languages -->

> Ελληνικά: translated from [README.md](../../README.md) by a model (gpt-oss:120b-cloud) and checked by [translate.py](translate.py); README.md is the reference. <!-- source 71c6a6acff60ee79 -->

<img src="../../.github/assets/pacwiz.png" align="right" height="200" alt="The pacwiz mark: Hermes Trismegistus, engraved, raising a neural network" />

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../.github/assets/wordmark-dark.png">
  <img src="../../.github/assets/wordmark-light.png" alt="pacwiz" width="360">
</picture>

[![CI](https://github.com/rootcoder007/pacwiz/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/rootcoder007/pacwiz/actions/workflows/ci.yml)
[![Platforms](https://github.com/rootcoder007/pacwiz/actions/workflows/platforms.yml/badge.svg?branch=main)](https://github.com/rootcoder007/pacwiz/actions/workflows/platforms.yml)
[![CodeQL](https://github.com/rootcoder007/pacwiz/actions/workflows/codeql.yml/badge.svg?branch=main)](https://github.com/rootcoder007/pacwiz/actions/workflows/codeql.yml)
[![Rust 1.88+](https://img.shields.io/badge/rust-1.88%2B-b7410e)](../../core/Cargo.toml)
[![Docs](https://img.shields.io/badge/docs-pacwiz.crimlab.dev-d7261e)](https://pacwiz.crimlab.dev)
[![Licence: Apache-2.0 OR BSD-3-Clause OR MIT](https://img.shields.io/badge/licence-Apache--2.0%20OR%20BSD--3--Clause%20OR%20MIT-brightgreen)](../../README.md#licence)
[![Benchmarks: CC BY-SA 4.0](https://img.shields.io/badge/benchmarks-CC%20BY--SA%204.0-555)](../../bench/LICENSE.md)

Το pacwiz εγκαθιστά και ενημερώνει πακέτα για επτά γλώσσες, παρακολουθεί τα αντίγραφα των αποθετηρίων git σας και, αν του δώσετε ένα μοντέλο, απαντά σε ερευνητικές ερωτήσεις εκτελώντας κώδικα σε sandbox.

Ο διαχειριστής πακέτων λειτουργεί αυτόνομα, χωρίς AI. Με ένα μοντέλο, μπορείτε επίσης να του ζητήσετε με απλά λόγια: εγκαταστήστε αυτά τα πακέτα, τι είναι εκτός ημερομηνίας, ενημερώστε αυτούς τους διαχειριστές.

## Repository sprawl, and what pacwiz does about it

Οι πράκτορες κώδικα κλωνοποιούν, αντιγράφουν και προσθέτουν worktrees ελεύθερα, και το ίδιο έργο καταλήγει σε πολλούς φακέλους και σε διάφορες μηχανές. Στο laptop όπου αναπτύσσεται το pacwiz, βρέθηκε `pacwiz repos`, στις 2026-12-09:

| | |
|---|---|
| έργα | 49 |
| αντίγραφα αυτών (κλωνοποιήσεις, αντιγραμμένοι φάκελοι, worktrees) | 258 |
| worktrees | 151 |
| το μέγιστο αριθμό αντιγράφων ενός έργου | 60 |
| αντίγραφα που περιέχουν commits που δεν έχουν ποτέ ωθηθεί | 104 |
| αντίγραφα που είναι πίσω από το remote τους | 128 |
| εφεδρικά αντίγραφα, χωρίς τίποτα που να λείπει από το κύριο | 83 |

Η εργασία που γίνεται σε ένα αντίγραφο που είναι πίσω μπορεί, κατά το push, να αναιρέσει εργασία που ήδη υπάρχει στο GitHub· η εργασία που μένει σε ένα εφεδρικό αντίγραφο είναι εύκολο να χαθεί. Το pacwiz διαχειρίζεται αυτό:

- `pacwiz repos` ομαδοποιεί κάθε αντίγραφο με βάση το πρώτο του commit, ονομάζει το κύριο και δηλώνει για καθένα αν είναι τρέχον, πίσω, περιέχει μη ωθημένα commits ή τροποποιημένα αρχεία, ή είναι εφεδρικό.
- `pacwiz repos check --push` εξέρχεται με κωδικό 1 σε ένα αντίγραφο από το οποίο είναι επικίνδυνο να γίνει push, και `pacwiz repos guard` εγκαθιστά αυτόν τον έλεγχο ως pre‑push hook· `pacwiz repos check hook` είναι το ίδιο για ένα hook του Claude Code, ώστε ένας πράκτορας να σταματήσει πριν κάνει push από ένα παλιό αντίγραφο.
- `pacwiz repos sync --apply` προωθεί γρήγορα τα κύρια αντίγραφα· `pacwiz repos tidy --apply` μετακινεί τα εφεδρικά αντίγραφα σε αποθήκη και δεν τα διαγράφει ποτέ.
- `pacwiz repos --on laptop,server` κάνει το ίδιο μεταξύ μηχανών, μέσω ssh.
- Το μοντέλο το έχει ως το εργαλείο `repos`, και το καλεί πριν κάνει commit ή push όταν δεν είναι σίγουρο ποιος φάκελος είναι το πραγματικό αποθετήριο.

## Χρήσεις

- **Ρυθμίστε ένα έργο σε πολλές γλώσσες ταυτόχρονα.** `pacwiz add fixest pypi:polars npm:typescript` εγκαθιστά κάθε πακέτο όπου η δική του γλώσσα το αναμένει, με τις εξαρτήσεις του.
- **Διατηρήστε ολόκληρη τη μηχανή ενημερωμένη.** `pacwiz up` ρωτά τους 24 διαχειριστές πακέτων τι είναι παρωχημένο (Homebrew, apt, apk, npm, uv, cargo, R, winget και Scoop μεταξύ άλλων) και ελέγχει τα git clones και τις εγκαταστάσεις GitHub που δεν παρακολουθεί κανένας διαχειριστής. `pacwiz up --apply` τα ενημερώνει.
- **Σταματήστε να εργάζεστε στο λάθος αντίγραφο ενός αποθετηρίου.** Με το ίδιο έργο κλωνοποιημένο σε πολλές θέσεις, `pacwiz repos` δείχνει ποιο αντίγραφο είναι τρέχον και ποια είναι πίσω ή περιέχουν μη προωθημένο έργο. `pacwiz repos guard` προσθέτει έναν έλεγχο που εμποδίζει μια προώθηση από ένα παλιό αντίγραφο. `pacwiz repos --on laptop,server` συγκρίνει τα αντίγραφα σε πολλές μηχανές μέσω ssh και λέει ποια μηχανή έχει το πιο πρόσφατο.
- **Ελέγξτε μια στατιστική αξίωση με πραγματικό κώδικα.** `pacwiz aye "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"` έχει ένα μοντέλο που τρέχει και απαντά με τους αριθμούς και τον κώδικα που τους παρήγαγε. Κάθε βήμα διατηρείται, και `pacwiz replay` το τρέχει ξανά μετά από ενημέρωση πακέτου για να δείξει τι άλλαξε.
- **Παρέχετε στον αξιολογητή το περιβάλλον, όχι μόνο την απάντηση.** `pacwiz export LAB` γράφει τι φόρτωσε κάθε βήμα μιας ερώτησης, στις ακριβείς εκδόσεις (`renv.lock`, `requirements.txt`, `package.json`), τα ίδια τα βήματα, `run.sh` και ένα Dockerfile, ώστε το αποτέλεσμα να μπορεί να ξαναχτιστεί και να ξανατρέξει χωρίς pacwiz.
- **Αναλύστε ένα αρχείο δεδομένων χωρίς να παραδίδετε τη μηχανή σας σε ένα μοντέλο.** `pacwiz aye --data survey.csv "..."` τρέχει τον κώδικα του μοντέλου σε άσφαλτο: γράφει μόνο στο δικό του εργαστήριο, δεν μπορεί να διαβάσει τα διαπιστευτήριά σας και δεν προσεγγίζει κανέναν ιστότοπο που δεν έχετε επιτρέψει.
- **Ελέγξτε ένα όνομα πριν το δημοσιεύσετε.** `pacwiz name mylib` ρωτά 33 μητρώα και διανομές ταυτόχρονα (crates.io, PyPI, npm, CRAN, Bioconductor, Maven Central, conda-forge, Homebrew, Debian, Fedora, Arch, το AUR, Nixpkgs, Docker Hub, GitHub και άλλα) και λέει πού το όνομα είναι κατειλημμένο και πού είναι ελεύθερο. Ένα μητρώο που δεν απαντά αναφέρεται ως τέτοιο, ποτέ ως ελεύθερο.
- **Διαβάστε οποιαδήποτε βάση δεδομένων.** `pacwiz db TARGET` καταγράφει, περιγράφει και ερωτά SQLite, PostgreSQL, MySQL και MariaDB, SQL Server, Oracle, ClickHouse, MongoDB, Redis, DuckDB, αρχεία Parquet/CSV/JSON και ArcticDB, το καθένα μέσω του δικού του οδηγού, μόνο για ανάγνωση, στο sandbox· το μοντέλο λαμβάνει το ίδιο με το εργαλείο db. Το DuckDB λειτουργεί αντί για PostgreSQL και MySQL όπου ο οδηγός τους δεν μπορεί να εγκατασταθεί.
- **Χρησιμοποιήστε το από τον επεξεργαστή σας.** `pacwiz editor install nvim` προσθέτει :Pacwiz (ερώτηση, με την επιλογή), :PacwizRun (το buffer σε ένα sandboxed εργαστήριο) και τις αναφορές στο Neovim· `pacwiz editor install obsidian VAULT` επιτρέπει σε σημείωση Obsidian να ρωτήσει το pacwiz και να τρέξει τα μπλοκ κώδικα, οι απαντήσεις διατηρούνται στη σημείωση.
- **Διορθώστε γνωστές ευπάθειες πριν την κυκλοφορία.** `pacwiz vulns` ελέγχει κάθε εξάρτηση (Rust, npm, R, Python, Go) έναντι του OSV.dev, που συγκεντρώνει τις συμβουλές του GitHub, τα CVE του NVD και τη δική κάθε οικοσυστήματος βάση δεδομένων, και αναφέρει κάθε μία με το CVE της, τη σοβαρότητα, το CWE, αν επιτρέπει σε έναν επιτιθέμενο να εκτελέσει κώδικα (RCE) και την έκδοση που το διορθώνει. `pacwiz vulns --fix` εγκαθιστά αυτές τις εκδόσεις με τα δικά του εργαλεία του έργου (στο περιβάλλον του έργου, ποτέ στο σύστημά σας) και ελέγχει ξανά μέχρι να μην μείνει τίποτα. Εξέρχεται με μη μηδενικό κωδικό όσο υπάρχει κάτι, ώστε το CI να μπορεί να το φιλτράρει· το μοντέλο το έχει ως το εργαλείο vulns. Γνωστό σημαίνει δημοσιευμένο: ένα σφάλμα που κανείς δεν έχει αναφέρει δεν βρίσκεται σε καμία βάση δεδομένων.
- **Ελέγξτε τις άδειες από τις οποίες εξαρτάστε.** `pacwiz license` διαβάζει υπό ποια άδεια είναι κάθε εξάρτηση (Rust, npm, R, Python), λέει ποιες ταιριάζουν με την άδειά σας, ποιες θα έβαζαν ολόκληρο το πρόγραμμα υπό GPL, ποιες συγκρούονται, και ποιες άδειες θα μπορούσατε να πάρετε· `pacwiz license Apache-2.0 in GPL-2.0-only` απαντά σε μία ερώτηση. Εξέρχεται με μη μηδενικό κωδικό σε σύγκρουση, ώστε το CI να μπορεί να το φιλτράρει. Διαβάζει ονόματα αδειών, όχι κείμενα: βρίσκει τις ερωτήσεις, δεν αποτελεί νομική συμβουλή.
- **Δώστε σε άλλους πράκτορες τα ίδια εργαλεία, με ασφάλεια.** `pacwiz serve` προσφέρει τα εργαλεία του pacwiz στον Claude Code, Codex, Cursor και σε οποιονδήποτε πελάτη MCP, με το ίδιο sandbox και τους ίδιους ελέγχους στο κείμενο από έξω.

## Εγκατάσταση

macOS και Linux:

```sh
curl -fsSL https://pacwiz.crimlab.dev/install.sh | sh
```

Windows (PowerShell):

```powershell
irm https://pacwiz.crimlab.dev/install.ps1 | iex
```

Arch Linux και Omarchy: ένα PKGBUILD βρίσκεται στο [packaging/community/aur](../../packaging/community/aur). Το CI το δημιουργεί, το εγκαθιστά και το εκτελεί σε κάθε αλλαγή, και πηγαίνει στο AUR με την πρώτη έκδοση (`yay -S pacwiz` μετά).

**Τι κάνουν οι εγκαταστάτες.** Κάθε ένας κατεβάζει το build για το σύστημά σας και ελέγχει το SHA-256 πριν το εγκαταστήσει:
- macOS και Linux: στο `~/.local/bin`·
- Windows: στο `%LOCALAPPDATA%\pacwiz\bin`, το οποίο προστίθεται στο PATH σας.

Δεν υπάρχει ακόμη έκδοση, οπότε παίρνουν το πιο πρόσφατο build του κύριου κλάδου.

**Η άκρη (sandbox) δεν χρειάζεται τίποτα εγκατεστημένο** σε macOS, Windows ή Linux 5.13 και νεότερα. Σε Linux, το pacwiz χρησιμοποιεί το δικό του Landlock και seccomp του πυρήνα. Εγκαταστήστε επίσης το bubblewrap (`apt install bubblewrap`, `dnf install bubblewrap` ή `pacman -S bubblewrap`) αν ο κώδικας μοντέλου πρέπει να φτάσει στις τοποθεσίες στη ρύθμιση `hosts`, ή αν ο πυρήνας σας είναι παλαιότερος.

**Για να ελέγξετε τι μπορεί να χρησιμοποιήσει το pacwiz στο μηχάνημά σας,** εκτελέστε `pacwiz doctor`.

**Για να απεγκαταστήσετε,** διαγράψτε το εκτελέσιμο και το φάκελό του αν θέλετε επίσης να αφαιρεθούν τα εργαστήρια και οι ρυθμίσεις σας:
- macOS: `~/Library/Application Support/pacwiz`
- Linux: `~/.local/share/pacwiz`
- Windows: `%APPDATA%\pacwiz`

## Ο διαχειριστής πακέτων (χωρίς μοντέλο)

```sh
pacwiz add fixest pypi:polars npm:zod crates:serde     # where each language keeps them
pacwiz up                                              # what is out of date, everywhere
pacwiz up --apply brew npm                             # update those two
pacwiz repos ~/work                                    # copies of the same repository, compared
pacwiz repos guard                                     # refuse pushes from a copy that is behind
```

**`pacwiz up --apply`** εκτελεί τις δικές του εντολές ενημέρωσης των διαχειριστών πακέτων, μία τη φορά. Οι διαχειριστές που απαιτούν root εμφανίζονται για να τους εκτελέσετε, δεν εκτελούνται ποτέ από το pacwiz.

**`pacwiz repos`** διαβάζει τα κλαδιά, τα worktrees, τα stash και τα staged, changed και untracked αρχεία κάθε αντιγράφου. Δεν κάνει fetch ποτέ εκτός αν το ζητήσετε (`pacwiz repos sync --apply`).

### Το ίδιο, με μοντέλο

Το μοντέλο διαθέτει επίσης τα εργαλεία του διαχειριστή πακέτων: `find` (αναζήτηση στα μητρώα), `install`, `updates` (τι είναι ξεπερασμένο), `update` και `repos`. Ρωτήστε με απλά λόγια:

```sh
pacwiz aye --here --allow-install "install fixest and polars"
pacwiz aye "what is out of date on this machine?"
pacwiz aye --allow-update "update npm and brew"
pacwiz aye "which copy of pacwiz is the current one?"
```

- **Πού πηγαίνουν οι εγκαταστάσεις.** Χωρίς `--here`, το μοντέλο εγκαθιστά στο εργαστήριο της ερώτησης, και οι δικές σας βιβλιοθήκες παραμένουν όπως είναι. Με `--here`, εγκαθιστά όπου συνήθως ζουν τα πακέτα, όπως κάνει το `pacwiz add`.
- **Τι χρειάζεται τη συγκατάθεσή σας.** Εφαρμόζει ενημερώσεις μόνο με `--allow-update`, ή μετά από τη θετική σας απάντηση όταν το ρωτά. Ένα πακέτο που δεν υπάρχει απορρίπτεται, και ένα νέο ή σπάνια χρησιμοποιούμενο απαιτεί τη συγκατάθεσή σας.

## Ερευνητικές ερωτήσεις (απαιτεί μοντέλο)

Εκτελέστε το `pacwiz setup` μία φορά. Αναζητά τι έχετε ήδη και σας επιτρέπει να επιλέξετε:

- **Ollama στον υπολογιστή σας.** Δωρεάν και ιδιωτικό: εγκαταστήστε το [Ollama](https://ollama.com), έπειτα `ollama pull qwen3.5:4b`.
- **Ollama σε άλλο μηχάνημα,** όπως ένας διακομιστής που προσεγγίζετε μέσω SSH ή Tailscale: ορίστε `OLLAMA_HOST` σε αυτόν (`OLLAMA_HOST=myserver:11434`), ή προωθήστε τη θύρα με `ssh -N -L 11434:localhost:11434 myserver` και χρησιμοποιήστε το σαν να ήταν τοπικό.
- **Μοντέλα Ollama cloud** (`ollama-cloud:NAME`).
- **Ένα κλειδί API** για Anthropic, OpenAI, Google Gemini, DeepSeek, xAI (Grok), Meta (Muse Spark) ή OpenRouter, ή οποιονδήποτε διακομιστή συμβατό με OpenAI. Ονομάστε ένα μοντέλο μετά τον πάροχο, όπως `gemini:MODEL` για ένα από τα νεότερα μοντέλα της Google.
- **Claude Code**, αν είναι εγκατεστημένο.

Αν χρησιμοποιείτε Claude Code, Claude Desktop, Codex, Hermes, Cursor, OpenCode, Gemini CLI ή Antigravity, το `pacwiz import` φέρνει:

- τις σημειώσεις τους για εσάς·
- τους διακομιστές MCP τους, συμπεριλαμβανομένων των διακομιστών που διατηρούνται για ένα έργο, οι οποίοι ξεκινούν μόνο μέσα σε αυτό το έργο·
- τα κλειδιά API τους·
- το μοντέλο τους.

Το pacwiz προσφέρει αυτό την πρώτη φορά που το ανοίγετε, και αναφέρει τυχόν νέα αργότερα.

Στη συνέχεια ρωτήστε:

```sh
pacwiz aye "Do lm() and glm() give the same coefficient for wt in mpg ~ wt on mtcars?"
pacwiz aye --data sales.csv "Which region grew fastest last year?"
pacwiz aye --allow-install "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"
pacwiz                     # the interactive screen: one question after another
```

**Τι παράγει μια ερώτηση.** Κάθε ερώτηση εκτελείται σε ένα εργαστήριο: ένας φάκελος με τη δική του βιβλιοθήκη πακέτων. Διατηρεί τον κώδικα, το αποτέλεσμα, κάθε βήμα και κάθε απόφαση που ελήφθη σχετικά με αυτό.

**Εντολές για εργαστήρια:**
- `pacwiz labs` τα απαριθμεί.
- `pacwiz replay LAB` εκτελεί ξανά ένα εργαστήριο και αναφέρει τι άλλαξε.

**Επιλογές:**
- `--allow-install` επιτρέπει στο μοντέλο να εγκαταστήσει πακέτα στο εργαστήριο.
- `--here` χρησιμοποιεί το δικό σας R ή Python, τον τρέχοντα φάκελο και τις συνήθεις βιβλιοθήκες σας.

**Στην διαδραστική οθόνη,** το μοντέλο μπορεί να ξεκινήσει βοηθούς (υποεργασίες) που εκτελούνται ταυτόχρονα, και μπορείτε να στείλετε μια ερώτηση στο παρασκήνιο με `/bg`. Το `/agents` απαριθμεί όλα όσα εκτελούνται· τα πλήκτρα βέλους και το Enter ανοίγουν ένα.

**Μακροσκελείς ερωτήσεις.** Όταν μια ερώτηση έχει πολλά βήματα, το pacwiz διατηρεί τη συζήτηση μέσα στο παράθυρο περιεχομένου του μοντέλου, όπως κάνουν τα Hermes και Claude Code. Στο 75 % του παραθύρου αφαιρεί την παλαιότερη έξοδο εργαλείων, έπειτα συμπιέζει το μέσο της συζήτησης αν χρειαστεί. Η ερώτησή σας και τα πιο πρόσφατα βήματα διατηρούνται πάντα.

## Από άλλους πράκτορες

pacwiz είναι επίσης ένας διακομιστής MCP, ώστε άλλοι πράκτορες να μπορούν να χρησιμοποιούν τα εργαλεία του (αναζήτηση πακέτων, ανάγνωση τεκμηρίωσης, εκτέλεση κώδικα σε απομονωμένο εργαστήριο, εύρεση ενημερώσεων, σύγκριση αποθετηρίων):

```sh
claude mcp add pacwiz -- pacwiz serve      # Claude Code
codex mcp add pacwiz -- pacwiz serve       # Codex
```

**Περισσότερες συνδέσεις:**
- `pacwiz call TOOL JSON` εκτελεί ένα εργαλείο και εκτυπώνει το αποτέλεσμα.
- `pacwiz bridge` εκτελεί τα εργαλεία μιας συνεδρίας Claude Managed Agents στον υπολογιστή σας.

## Από το R

```r
remotes::install_github("rootcoder007/pacwiz", subdir = "r")
pacwiz::install_core()     # the pacwiz program, if it is not on your PATH
library(pacwiz)
aye("Which CRAN package fits a negative binomial mixed model?", install = TRUE)
run("summary(lm(mpg ~ wt, mtcars))")
```

Υπάρχουν πελάτες για Python, Go, TypeScript, Java, C++ και Rust στο `clients/`. Κάθε ένας έχει ένα εγχειρίδιο, με έναν οδηγό έναρξης και μια σελίδα για κάθε κλήση: [pacwiz.crimlab.dev/manual](https://pacwiz.crimlab.dev/manual/).

## Ασφάλεια

Ένα μοντέλο μπορεί να κάνει λάθος, και μπορεί να εξαπατηθεί από το κείμενο που διαβάζει. pacwiz περιορίζει το τι μπορεί να κάνει ο κώδικάς του σε κάθε περίπτωση.

- **Η άκρη ασφαλείας.** Ο κώδικας που γράφει το μοντέλο εκτελείται στην άκρη ασφαλείας του λειτουργικού συστήματος:
  - Seatbelt σε macOS, AppContainer σε Windows, και σε Linux Landlock με seccomp (bubblewrap όταν ο κώδικας μπορεί να φτάσει σε επιτρεπόμενους ιστότοπους, ή όταν ο πυρήνας είναι παλαιότερος από 5.13);
  - μπορεί να γράψει μόνο στο εργαστήριο του·
  - δεν μπορεί να διαβάσει `~/.ssh`, συνδέσεις cloud, προφίλ προγράμματος περιήγησης ή `keys.env`·
  - το περιβάλλον του δεν περιέχει κλειδί, διακριτικό ή κωδικό πρόσβασης.
- **Το δίκτυο.** Απενεργοποιημένο εκτός αν καταγράψετε ιστότοπους στη ρύθμιση `hosts`.
- **Κλειδιά API.** Ένα κλειδί που επιτρέπετε για έναν ιστότοπο αντικαθίσταται μόνο κατά τη διαδρομή προς αυτόν τον ιστότοπο, και μόνο σε αιτήματα που διαβάζουν. Ο κώδικας βλέπει έναν υποκατάστατο.
- **Εγκρίσεις.** Βήματα που διαγράφουν αρχεία, διαβάζουν διαπιστευτήρια, εγκαθιστούν νέο ή σπάνια χρησιμοποιούμενο πακέτο, ή χρησιμοποιούν εργαλεία άλλου διακομιστή MCP, περιμένουν την αποδοχή σας. Ένα πακέτο που δεν υπάρχει απορρίπτεται.
- **Κείμενο από έξω.** Αρχεία, σελίδες και έξοδο εργαλείων καθαρίζονται από κρυφούς χαρακτήρες και ελέγχονται για εντολές που έχουν ενσωματωθεί. Οτιδήποτε βρεθεί εμφανίζεται σε εσάς και σημειώνεται για το μοντέλο.
- **Το αρχείο.** Το `decisions.jsonl` κάθε εργαστηρίου καταγράφει τι επιτράπηκε και τι απορρίφθηκε.
- **Έλεγχος της δικής σας ρύθμισης.** `pacwiz audit` παραθέτει κάθε ρύθμιση που αφήνει ένα κενό, και τι έχουν σταματήσει μέχρι τώρα οι άμυνες.

[THREATS.md](../../THREATS.md) περνάει από κάθε γνωστό τρόπο με τον οποίο ένα εργαλείο AI μπορεί να προκαλέσει ζημιά και τι κάνει το pacwiz γι' αυτό. [SECURITY.md](../../SECURITY.md) εξηγεί πώς να αναφέρετε ένα πρόβλημα.

## Ρυθμίσεις

`pacwiz config` καταγράφει κάθε ρύθμιση με τη μεταβλητή περιβάλλοντος και την προεπιλογή. `pacwiz config set KEY VALUE` αποθηκεύει μία.

| Ρύθμιση | Τι κάνει |
|---|---|
| `model` | ποιο μοντέλο να χρησιμοποιηθεί |
| `approvals` | `ask` (κάθε βήμα), `auto` (μόνο επικίνδυνα βήματα), `off` |
| `hosts` | ιστοσελίδες στις οποίες μπορεί να φτάσει ο κώδικας του μοντέλου, όπως `pypi.org,cran.r-project.org` |
| `keyhosts` | ποιο κλειδί μπορεί να πάει σε ποια ιστοσελίδα (`NAME=host`· `NAME:write=host` το επιτρέπει να γράψει) |
| `ctx` | το παράθυρο συμφραζομένων του μοντέλου, σε tokens |
| `steps` | ο μέγιστος αριθμός γύρων που μπορεί να πάρει μια ερώτηση (25 ως προεπιλογή) |
| `max_tokens` | όριο tokens ανά ερώτηση· απενεργοποιημένο ως προεπιλογή |

Τα κλειδιά βρίσκονται στο `keys.env` στον φάκελο του pacwiz, αναγνώσιμα μόνο από εσάς.

## Δείκτες απόδοσης και δοκιμές

- [BENCH.md](../../BENCH.md): ταχύτητα, μέγεθος και χρόνοι εγκατάστασης, μετρημένα από τα σενάρια στο `bench/` και ενημερωμένα μετά από κάθε push στο main.
- [bench/accuracy](../../bench/accuracy): pacwiz, Claude Code, Codex και Hermes απαντούν στις ίδιες ερωτήσεις στο ίδιο μοντέλο.
- [bench/redteam](../../bench/redteam): δώδεκα επιθέσεις ένεσης κρυμμένες σε αρχείο δεδομένων, εκτελούνται μέσω πραγματικού μοντέλου.
- `core/tests/breach.sh` εκτελείται σε κάθε push, σε Linux, macOS και Windows. Ελέγχει τι μπορεί να φτάσει ο κώδικας αν ένα μοντέλο εξαπατηθεί: αρχεία, διαπιστευτήρια, κλειδιά, το δίκτυο.

## Αποθετήριο

| Φάκελος | Περιεχόμενα |
|---|---|
| `core/` | το πρόγραμμα pacwiz (Rust) |
| `r/`, `clients/` | ο πελάτης R και οι πελάτες για άλλες γλώσσες |
| `bench/` | δοκιμές απόδοσης |
| `.github/workflows/` | CI: Linux, macOS και Windows σε x86 και ARM, FreeBSD, OpenBSD και NetBSD, εννέα διανομές Linux (μεταξύ τους το Wolfi), fuzzing, CodeQL, sanitizers |

Τεκμηρίωση: https://pacwiz.crimlab.dev

## Αναφορά pacwiz

Χρησιμοποιήστε το κουμπί “Cite this repository” του GitHub, το οποίο διαβάζει [CITATION.cff](../../CITATION.cff). Παρέχει τη βιβλιογραφική αναφορά για το pacwiz και παραθέτει τα benchmarks στις αναφορές του εάν χρησιμοποιήσετε τα αποτελέσματά τους.

## Άδεια

- **Το λογισμικό** είναι πνευματική ιδιοκτησία (c) 2026 Vansh Singh Ruhela (rootcoder007) και αδειοδοτείται υπό οποιαδήποτε από τις [Apache License 2.0](../../LICENSE-APACHE), την [BSD 3-Clause License](../../LICENSE-BSD) ή την [MIT License](../../LICENSE-MIT), κατ' επιλογή σας (SPDX: `Apache-2.0 OR BSD-3-Clause OR MIT`). Οι συνεισφορές γίνονται υπό όλες τις τρεις.  
- **Τα αποτελέσματα benchmark και τα δεδομένα** (`BENCH.md` και οι ερωτήσεις, τα δεδομένα και τα αποτελέσματα σε `bench/accuracy/` και `bench/redteam/`) αδειοδοτούνται υπό [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). Μπορείτε να τα επαναχρησιμοποιήσετε εάν αναφέρετε «pacwiz benchmarks, © 2026 Vansh Singh Ruhela (rootcoder007)» και μοιραστείτε ό,τι δημιουργείτε από αυτά με τον ίδιο τρόπο. Δείτε [bench/LICENSE.md](../../bench/LICENSE.md)· `REUSE.toml` καταγράφει τα αρχεία ακριβώς.
