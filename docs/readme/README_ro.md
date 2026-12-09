<!-- languages -->
<div align="center">

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · **Română** · [Български](README_bg.md)

</div>
<!-- /languages -->

> Română: translated from [README.md](../../README.md) by a model (gpt-oss:120b-cloud) and checked by [translate.py](translate.py); README.md is the reference. <!-- source bdf8150fdd22c509 -->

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
[![OpenSSF Best Practices](https://www.bestpractices.dev/projects/17879/badge)](https://www.bestpractices.dev/projects/17879)
[![Benchmarks: CC BY-SA 4.0](https://img.shields.io/badge/benchmarks-CC%20BY--SA%204.0-555)](../../bench/LICENSE.md)

pacwiz instalează și actualizează pachete pentru șapte limbaje, urmărește copiile depozitelor tale git și, dacă îi oferi un model, răspunde la întrebări de cercetare prin rularea de cod într-un sandbox.

Managerul de pachete funcționează de unul singur, fără AI. Cu un model, poți, de asemenea, să îi ceri în cuvinte simple: instalează aceste pachete, ce este învechit, actualizează acești manageri.

## Împrăștierea depozitelor și ce face pacwiz în legătură cu ea

Agentii de codare clonează, copiază și adaugă worktree-uri liber, iar același proiect ajunge în multe dosare și pe mai multe mașini. Pe laptopul pe care este dezvoltat pacwiz, `pacwiz repos` găsit, pe 2026-12-09:

| | |
|---|---|
| proiecte | 49 |
| copii ale lor (clone-uri, dosare copiate, worktree-uri) | 258 |
| worktree-uri | 151 |
| cel mai mare număr de copii ale unui proiect | 60 |
| copii care conțin commit-uri care nu au fost niciodată împinse | 104 |
| copii în urmă față de remote | 128 |
| copii de rezervă, fără nimic ce lipsește din principală | 83 |

Lucrul efectuat într-o copie care este în urmă poate anula, la push, munca deja existentă pe GitHub; munca lăsată într-o copie de rezervă este ușor de pierdut. pacwiz ține evidența acestora:

- `pacwiz repos` grupează fiecare copie după primul său commit, denumește copia principală și indică pentru fiecare dacă este curentă, în urmă, conține commit-uri neîmpinse sau fișiere modificate, sau este de rezervă.
- `pacwiz repos check --push` iese cu codul 1 într-o copie din care este riscant să se facă push, și `pacwiz repos guard` instalează această verificare ca hook pre‑push; `pacwiz repos check hook` este același lucru pentru un hook Claude Code, astfel încât un agent este oprit înainte să facă push dintr-o copie învechită.
- `pacwiz repos sync --apply` avansează rapid copiile principale; `pacwiz repos tidy --apply` mută copiile de rezervă într-un pod și nu le șterge niciodată.
- `pacwiz repos --on laptop,server` face același lucru între mașini, prin ssh.
- Modelul îl are ca instrument `repos` și îl apelează înainte de a face commit sau push când nu este sigur care dosar este depozitul real.

## Utilizări

- **Configurează un proiect în mai multe limbaje simultan.** `pacwiz add fixest pypi:polars npm:typescript` instalează fiecare pachet acolo unde limbajul său îl așteaptă, cu dependențele sale.  
- **Menține o mașină întreagă la zi.** `pacwiz up` întreabă cei 24 de manageri de pachete pe care îi cunoaște ce este învechit (Homebrew, apt, apk, npm, uv, cargo, R, winget și Scoop printre alții) și verifică clonele git și instalările GitHub pe care niciun manager nu le urmărește. `pacwiz up --apply` le actualizează.  
- **Încetează să lucrezi în copia greșită a unui depozit.** Cu același proiect clonat în mai multe locuri, `pacwiz repos` indică care copie este curentă și care sunt în urmă sau conțin lucrări neîmpinse. `pacwiz repos guard` adaugă o verificare care oprește un push dintr-o copie învechită. `pacwiz repos --on laptop,server` compară copiile pe mai multe mașini prin ssh și spune care mașină are cea mai recentă.  
- **Verifică o afirmație statistică cu cod real.** `pacwiz aye "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"` are un model care rulează ambele și răspunde cu numerele și codul care le-a generat. Fiecare pas este păstrat, și `pacwiz replay` îl rulează din nou după o actualizare de pachet pentru a arăta ce s-a schimbat.  
- **Oferă unui recenzent mediul, nu doar răspunsul.** `pacwiz export LAB` scrie ce a încărcat fiecare pas al unei întrebări, la versiunile exacte (`renv.lock`, `requirements.txt`, `package.json`), pașii înșiși, `run.sh` și un Dockerfile, astfel încât rezultatul să poată fi reconstruit și rulat din nou fără pacwiz.  
- **Analizează un fișier de date fără a-ți preda mașina unui model.** `pacwiz aye --data survey.csv "..."` rulează codul modelului într-un sandbox: scrie doar în laboratorul său, nu poate citi acreditările tale și nu accesează niciun site pe care nu l-ai permis.  
- **Verifică un nume înainte de a-l publica.** `pacwiz name mylib` întreabă 33 de registre și distribuții simultan (crates.io, PyPI, npm, CRAN, Bioconductor, Maven Central, conda-forge, Homebrew, Debian, Fedora, Arch, AUR, Nixpkgs, Docker Hub, GitHub și altele) și spune unde numele este luat și unde este liber. Un registru care nu răspunde este raportat ca atare, niciodată ca liber.  
- **Citește orice bază de date.** `pacwiz db TARGET` listează, descrie și interoghează SQLite, PostgreSQL, MySQL și MariaDB, SQL Server, Oracle, ClickHouse, MongoDB, Redis, DuckDB, fișiere Parquet/CSV/JSON și ArcticDB, fiecare prin propriul său driver, numai în citire, în sandbox; modelul primește același lucru ca instrumentul db. DuckDB înlocuiește PostgreSQL și MySQL acolo unde driverul lor nu se poate instala.  
- **Folosește-l din editorul tău.** `pacwiz editor install nvim` adaugă :Pacwiz (întreabă, cu selecția), :PacwizRun (bufferul într-un laborator sandbox) și rapoartele în Neovim; `pacwiz editor install obsidian VAULT` permite unei note Obsidian să întrebe pacwiz și să ruleze blocurile de cod, răspunsurile fiind păstrate în notă.  
- **Remediază vulnerabilitățile cunoscute înainte de a livra.** `pacwiz vulns` verifică fiecare dependență (Rust, npm, R, Python, Go) față de OSV.dev, care adună avizele de pe GitHub, CVE‑urile NVD și baza de date proprie a fiecărui ecosistem, și raportează fiecare cu CVE‑ul său, severitatea, CWE, dacă permite unui atacator să ruleze cod (RCE) și versiunea care îl corectează. `pacwiz vulns --fix` instalează acele versiuni cu instrumentele proprii ale proiectului (în mediul proiectului, niciodată în sistemul tău) și verifică din nou până nu rămâne nimic. Iese cu cod diferit de zero cât timp mai există una, astfel CI poate bloca pe baza ei; modelul îl are ca instrument de vulnerabilități. Cunoscut înseamnă publicat: o defectă pe care nimeni nu a raportat-o nu apare în nicio bază de date.  
- **Verifică licențele de care depinzi.** `pacwiz license` citește sub ce licență este fiecare dependență (Rust, npm, R, Python), spune care se potrivesc cu licența ta, care ar trage întregul program sub GPL, care intră în conflict și ce licențe ai putea adopta; `pacwiz license Apache-2.0 in GPL-2.0-only` răspunde la o întrebare. Iese cu cod diferit de zero în caz de conflict, astfel CI poate bloca pe baza ei. Citește numele licențelor, nu textele: găsește întrebările, nu este consiliere juridică.  
- **Oferă altor agenți aceleași instrumente, în siguranță.** `pacwiz serve` oferă instrumentele pacwiz către Claude Code, Codex, Cursor și orice client MCP, cu același sandbox și aceleași verificări pe textul din exterior. În sens invers, `pacwiz mcp add rea` dă modelului pacwiz instrumentele de inginerie inversă [REA](https://github.com/morluto/rea) și `pacwiz mcp add sculta` [Sculta](https://github.com/wrong-nebula/sculta) pentru modelare 3D; orice server MCP poate fi adăugat în același mod.

## Cerințe

| | |
|---|---|
| **Sisteme** | Linux (x86_64, aarch64; glibc sau musl), macOS (Apple silicon, Intel), Windows (x86_64, arm64): precompilate. FreeBSD, OpenBSD și NetBSD: construite din sursă de instalator (CI compilează și testează toate trei). |
| **Sandbox** | Nimic de instalat pe macOS (Seatbelt), Windows (AppContainer) sau Linux 5.13 și ulterior (Landlock și seccomp). Pe Linux, bubblewrap și el dacă codul modelului trebuie să ajungă la site-urile din setarea ta `hosts`, sau dacă kernelul tău este mai vechi. Pe Windows, accesul la site-urile permise necesită o excepție de loopback o singură dată, care necesită un administrator. |
| **Un model** (doar pentru întrebări) | Ollama, pe mașina ta sau pe alta; sau o cheie API pentru Anthropic, OpenAI, Google Gemini, DeepSeek, xAI Grok, Meta Muse sau OpenRouter; sau Claude Code. Managerul de pachete, `repos`, `name`, `license`, `vulns` și `db` nu necesită nimic. |
| **Limbaje** (doar cele pe care le folosești) | R 4.1+; Python 3.9+ (uv face instalările mai rapide); Node.js 22.6+ (TypeScript rulează nativ din 22.6); Go; Rust; Java (un JDK, pentru agentul proxy); Ruby. `git` pentru `pacwiz repos`, `ssh` pentru `--on`. |
| **Clienți** | R 4.1+, Python 3.9+, Node.js 22.6+, Go 1.26+, Java 11+, C++17, Rust 1.80+, Ruby 3.1+, .NET 8+, fiecare cu programul pacwiz pe `PATH`. |
| **Construire din sursă** | Rust 1.88+ (`cargo`), și `git` sau un instrument de descărcare. |

`pacwiz doctor` spune ce a găsit pe mașina ta.

## Instalare

macOS și Linux:

```sh
curl -fsSL https://pacwiz.crimlab.dev/install.sh | sh
```

Fără curl? La fel cu wget (funcționează și busybox), iar instalatorul apoi descarcă cu wget:

```sh
wget -qO- https://pacwiz.crimlab.dev/install.sh | sh
```

Windows (PowerShell):

```powershell
irm https://pacwiz.crimlab.dev/install.ps1 | iex
```

De la `cmd`, sau acolo unde scripturile nu pot rula dintr-un pipe (`curl.exe` vine cu Windows 10 și ulterior):

```bat
curl.exe -fsSLo install.ps1 https://pacwiz.crimlab.dev/install.ps1
powershell -ExecutionPolicy Bypass -File install.ps1
```

**Manual, fără niciun instrument de descărcare:** ia fișierul pentru sistemul tău de la [cel mai nou build](https://github.com/rootcoder007/pacwiz/releases/tag/dev) într-un browser (`pacwiz-linux-x86_64`, `pacwiz-macos-aarch64`, `pacwiz-windows-x86_64.exe` și așa mai departe), cu `.sha256`, verifică-l (`sha256sum pacwiz-linux-x86_64`, `shasum -a 256` pe macOS, `Get-FileHash` pe Windows), fă-l executabil (`chmod +x`) și pune-l în `PATH` ca `pacwiz`. Fiecare fișier are, de asemenea, un pachet Sigstore (`.sigstore.json`) pentru `cosign verify-blob`.

**Din sursă** (Rust 1.88+): `cargo install --locked --git https://github.com/rootcoder007/pacwiz pacwiz`.

Arch Linux și Omarchy: un PKGBUILD se află în [packaging/community/aur](../../packaging/community/aur). CI îl compilează, îl instalează și îl rulează la fiecare modificare.

**Ce fac instalatoarele.** Fiecare descarcă build-ul pentru sistemul tău și verifică SHA-256 înainte de a-l instala:
- macOS și Linux: în `~/.local/bin`;
- Windows: în `%LOCALAPPDATA%\pacwiz\bin`, pe care îl adaugă la PATH.

Încă nu există o versiune oficială, așa că iau cel mai nou build al ramurii principale.

**Sandbox-ul nu necesită nimic instalat** pe macOS, Windows sau Linux 5.13 și ulterior. Pe Linux, pacwiz folosește Landlock și seccomp proprii ale kernel-ului. Instalează și bubblewrap (`apt install bubblewrap`, `dnf install bubblewrap` sau `pacman -S bubblewrap`) dacă codul model ar trebui să ajungă la site-urile din setarea `hosts`, sau dacă kernel-ul tău este mai vechi.

**Pentru a verifica ce poate folosi pacwiz pe mașina ta,** rulează `pacwiz doctor`.

**Pentru a dezinstala,** șterge binarul și folderul său dacă vrei să elimini și laboratoarele și setările tale:
- macOS: `~/Library/Application Support/pacwiz`
- Linux: `~/.local/share/pacwiz`
- Windows: `%APPDATA%\pacwiz`

## After the first release

Nothing is published yet. Each release will go to these, from the release workflows in this repository (`release.yml`, `publish.yml`, which dry-run every channel before then):

| where | what | how you will install |
|---|---|---|
| GitHub Releases | the program for every system, with SHA-256, Sigstore signatures, SBOM and SLSA provenance | the installers above |
| Homebrew | the program (tap `rootcoder007/pacwiz`) | `brew install rootcoder007/pacwiz/pacwiz` |
| crates.io | the program and the Rust client | `cargo install pacwiz`; `cargo add pacwiz-client` |
| PyPI | the Python client | `pip install pacwiz` |
| npm | the TypeScript client | `npm install pacwiz` |
| Go | the Go client (tag `clients/go/vX.Y.Z`) | `go get github.com/rootcoder007/pacwiz/clients/go` |
| Maven Central | the Java client | `io.github.rootcoder007:pacwiz` |
| RubyGems | the Ruby client | `gem install pacwiz` |
| NuGet | the .NET client | `dotnet add package Pacwiz` |
| r-universe, then CRAN | the R client | `install.packages("pacwiz", repos = "https://rootcoder007.r-universe.dev")` |
| GitHub Container Registry | a Wolfi image | `docker run --rm ghcr.io/rootcoder007/pacwiz` |
| AUR | Arch Linux, Omarchy | `yay -S pacwiz` |
| COPR | Fedora, EPEL | `sudo dnf copr enable rootcoder007/pacwiz && sudo dnf install pacwiz` |
| openSUSE Build Service | openSUSE, Debian, Ubuntu | the repository on build.opensuse.org |
| Scoop, winget | Windows (the manifests are made by `publish.yml` and sent at release) | `scoop install pacwiz`; `winget install pacwiz` |
| T2 SDE | T2 Linux (the package is being prepared, as noqtis's is, for the T2 mirrors on crimlab.dev and noqtis.dev) | `t2 install pacwiz` |

## Managerul de pachete (nu este necesar modelul)

```sh
pacwiz add fixest pypi:polars npm:zod crates:serde     # where each language keeps them
pacwiz up                                              # what is out of date, everywhere
pacwiz up --apply brew npm                             # update those two
pacwiz repos ~/work                                    # copies of the same repository, compared
pacwiz repos guard                                     # refuse pushes from a copy that is behind
```

**`pacwiz up --apply`** rulează comenzile de actualizare ale managerului de pachete, una câte una. Managerii care necesită root sunt afișați pentru a le rula, niciodată nu sunt rulați de pacwiz.

**`pacwiz repos`** citește ramurile, worktree-urile, stash-urile și fișierele în stagiu, modificate și neînregistrate ale fiecărei copii. Nu face niciodată fetch decât dacă îi ceri (`pacwiz repos sync --apply`).

### Același lucru, cu un model

Modelul are și el instrumentele managerului de pachete: `find` (caută în registre), `install`, `updates` (ce este învechit), `update` și `repos`. Întreabă în cuvinte simple:

```sh
pacwiz aye --here --allow-install "install fixest and polars"
pacwiz aye "what is out of date on this machine?"
pacwiz aye --allow-update "update npm and brew"
pacwiz aye "which copy of pacwiz is the current one?"
```

- **Unde se fac instalările.** Fără `--here`, modelul instalează în laboratorul întrebării, iar bibliotecile tale rămân așa cum sunt. Cu `--here`, instalează acolo unde pachetele trăiesc de obicei, așa cum face `pacwiz add`.
- **Ce necesită acordul tău.** Aplică actualizări doar cu `--allow-update`, sau după ce spui da când îți cere. Un pachet care nu există este refuzat, iar unul nou sau puțin utilizat necesită acordul tău.

## Întrebări de cercetare (necesită un model)

Rulează `pacwiz setup` o dată. Caută ce ai deja și îți permite să alegi:

- **Ollama pe mașina ta.** Gratuit și privat: instalează [Ollama](https://ollama.com), apoi `ollama pull qwen3.5:4b`.
- **Ollama pe o altă mașină,** cum ar fi un server la care ajungi prin SSH sau Tailscale: setează `OLLAMA_HOST` la el (`OLLAMA_HOST=myserver:11434`), sau redirecționează portul cu `ssh -N -L 11434:localhost:11434 myserver` și folosește-l ca și cum ar fi local.
- **Modele Ollama în cloud** (`ollama-cloud:NAME`).
- **O cheie API** pentru Anthropic, OpenAI, Google Gemini, DeepSeek, xAI (Grok), Meta (Muse Spark) sau OpenRouter, sau orice server compatibil cu OpenAI. Numește un model după furnizor, cum ar fi `gemini:MODEL` pentru unul dintre modelele noi ale Google.
- **Claude Code**, dacă este instalat.

Dacă folosești Claude Code, Claude Desktop, Codex, Hermes, Cursor, OpenCode, Gemini CLI sau Antigravity, `pacwiz import` aduce:
- notele lor despre tine;
- serverele lor MCP, inclusiv servere păstrate pentru un singur proiect, care apoi pornesc doar în interiorul acelui proiect;
- cheile lor API;
- modelul lor.

pacwiz oferă acest lucru prima dată când îl deschizi și menționează orice noutate ulterior.

Apoi întreabă:

```sh
pacwiz aye "Do lm() and glm() give the same coefficient for wt in mpg ~ wt on mtcars?"
pacwiz aye --data sales.csv "Which region grew fastest last year?"
pacwiz aye --allow-install "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"
pacwiz                     # the interactive screen: one question after another
```

**Ce produce o întrebare.** Fiecare întrebare rulează într-un laborator: un dosar cu propria bibliotecă de pachete. Păstrează codul, rezultatul, fiecare pas și fiecare decizie luată în legătură cu el.

**Comenzi pentru laboratoare:**
- `pacwiz labs` le listează.
- `pacwiz replay LAB` rulează din nou un laborator și raportează ce s-a schimbat.

**Opțiuni:**
- `--allow-install` permite modelului să instaleze pachete în laborator.
- `--here` folosește propriul tău R sau Python, dosarul curent și bibliotecile tale obișnuite.

**În ecranul interactiv,** modelul poate porni asistenți (subtaskuri) care rulează în același timp, și poți trimite o întrebare în fundal cu `/bg`. `/agents` listează tot ce rulează; tastele săgeți și Enter deschid una.

**Întrebări lungi.** Când o întrebare are multe etape, pacwiz păstrează conversația în interiorul ferestrei de context a modelului, așa cum fac Hermes și Claude Code. La 75% din fereastră taie ieșirea veche a instrumentelor, apoi comprimă mijlocul conversației dacă este necesar. Întrebarea ta și ultimele etape sunt întotdeauna păstrate.

## De la alți agenți

pacwiz este, de asemenea, un server MCP, astfel încât alți agenți pot folosi instrumentele sale (căutare de pachete, citire de documentație, rulare de cod într-un laborator sandbox, găsire de actualizări, comparare de depozite):

```sh
pacwiz connect              # the agents found here, and which have pacwiz
pacwiz connect all          # add pacwiz to every one of them
pacwiz connect cursor zed   # or name them
pacwiz connect remove cursor
```

`pacwiz connect` cunoaște 38 de agenți și unde fiecare își păstrează setările MCP, pe Linux, macOS și Windows: Claude Code și Claude Desktop, Codex, Cursor, VS Code (și Copilot în el), Copilot CLI, Gemini CLI, Antigravity, OpenCode, Hermes, Windsurf și Devin, Cline, Zed, Goose, Kiro, Qwen Code, Trae, Junie, Factory Droid, Amp, Kilo Code, Grok Build, Mistral Vibe, LM Studio și altele (lista urmează catalogul [REA](https://github.com/morluto/rea)). Unde un agent are propria comandă pentru aceasta (`claude mcp add`, `codex mcp add`, `code --add-mcp`), se folosește acea comandă; în caz contrar, fișierul de setări al agentului primește intrarea pentru pacwiz în forma specifică acelui fișier, păstrând toate celelalte setări și salvând o copie a fișierului vechi lângă el (`FILE.pacwiz-backup`). Un fișier de setări cu comentarii rămâne neschimbat, iar pacwiz afișează intrarea de adăugat manual. `--dry-run` arată ce s‑ar schimba.

Comanda scrisă este calea absolută a pacwiz, deoarece o aplicație pornită din doc sau meniu nu vede `PATH` shell‑ului tău; `--use-path` scrie simplu `pacwiz` în schimb, pentru un pacwiz care se mută (de exemplu un manager de versiuni). Manual, este același lucru:

```sh
claude mcp add pacwiz -- pacwiz serve      # Claude Code
codex mcp add pacwiz -- pacwiz serve       # Codex
```

**Mai multe conexiuni:**
- `pacwiz call TOOL JSON` rulează un instrument și afișează rezultatul.
- `pacwiz bridge` rulează instrumentele unei sesiuni Claude Managed Agents pe mașina ta.

## Din R

```r
remotes::install_github("rootcoder007/pacwiz", subdir = "r")   # or pak::pak("rootcoder007/pacwiz/r")
pacwiz::install_core()     # the pacwiz program, if it is not on your PATH
library(pacwiz)
aye("Which CRAN package fits a negative binomial mixed model?", install = TRUE)
run("summary(lm(mpg ~ wt, mtcars))")
```

Fără remotes sau pak, R de bază face asta:

```r
install.packages("jsonlite")                       # its one dependency outside base R
f <- tempfile(fileext = ".tar.gz")
download.file("https://codeload.github.com/rootcoder007/pacwiz/tar.gz/HEAD", f, mode = "wb")
d <- tempfile(); untar(f, exdir = d)
install.packages(file.path(d, list.files(d), "r"), repos = NULL, type = "source")
```

Există clienți pentru Python, Go, TypeScript, Java, C++, Rust, Ruby și .NET în `clients/`. Fiecare are un manual, cu un ghid de început și o pagină pentru fiecare apel: [pacwiz.crimlab.dev/manual](https://pacwiz.crimlab.dev/manual/).

## Siguranță

Un model poate să greșească și poate fi păcălit de textul pe care îl citește. pacwiz limitează ce poate face codul său în ambele cazuri.

- **The sandbox.** Codul pe care îl scrie modelul rulează în sandbox‑ul sistemului de operare:
  - Seatbelt pe macOS, un AppContainer pe Windows și pe Linux Landlock cu seccomp (bubblewrap când codul poate ajunge la site‑uri permise sau când kernelul este mai vechi de 5.13);
  - poate scrie doar în laboratorul său;
  - nu poate citi `~/.ssh`, autentificări în cloud, profiluri de browser sau `keys.env`;
  - mediul său nu conține nicio cheie, token sau parolă.
- **The network.** Dezactivată, cu excepția cazului în care listezi site‑uri în setarea `hosts`.
- **API keys.** O cheie pe care o permiți pentru un site este înlocuită doar pe drumul spre acel site și numai în cererile de citire. Codul vede un înlocuitor.
- **Approvals.** Pașii care șterg fișiere, citesc acreditări, instalează un pachet nou sau puțin folosit, sau folosesc instrumente ale altui server MCP așteaptă confirmarea ta. Un pachet inexistent este refuzat.
- **Text from outside.** Fișierele, paginile și ieșirile instrumentelor sunt curățate de caractere ascunse și verificate pentru comenzi injectate. Orice găsit îți este arătat și marcat pentru model.
- **The record.** Fiecare `decisions.jsonl` al laboratorului înregistrează ce a fost permis și refuzat.
- **Checking your own setup.** `pacwiz audit` enumeră orice setare care lasă o deschidere și ce au blocat până acum apărările.

[THREATS.md](../../THREATS.md) trece prin fiecare metodă cunoscută prin care un instrument AI poate face rău și ce face pacwiz în legătură cu aceasta. [SECURITY.md](../../SECURITY.md) spune cum să raportezi o problemă.

## Setări

`pacwiz config` enumeră fiecare setare cu variabila de mediu și valoarea implicită. `pacwiz config set KEY VALUE` salvează una.

| Setare | Ce face |
|---|---|
| `model` | care model să fie utilizat |
| `approvals` | `ask` (fiecare pas), `auto` (doar pașii riscanți), `off` |
| `hosts` | site-urile la care poate ajunge codul modelului, cum ar fi `pypi.org,cran.r-project.org` |
| `keyhosts` | ce cheie poate merge la ce site (`NAME=host`; `NAME:write=host` permite scrierea) |
| `ctx` | fereastra de context a modelului, în tokeni |
| `steps` | numărul maxim de tururi pe care le poate avea o întrebare (25 implicit) |
| `max_tokens` | o limită de tokeni per întrebare; dezactivată implicit |

Cheile se află în `keys.env` în folderul pacwiz, citibile doar de tine.

## Benchmark-uri și teste

- [BENCH.md](../../BENCH.md): viteză, dimensiune și timpi de instalare, măsurate de scripturile din `bench/` și actualizate după fiecare push către main.
- [bench/accuracy](../../bench/accuracy): pacwiz, Claude Code, Codex și Hermes răspunzând la aceleași întrebări pe același model.
- [bench/redteam](../../bench/redteam): doisprezece atacuri de injecție ascunse într-un fișier de date, rulate printr-un model real.
- `core/tests/breach.sh` rulează la fiecare push, pe Linux, macOS și Windows. Verifică ce cod poate accesa dacă un model este păcălit: fișiere, credențiale, chei, rețeaua.

## Depozit

| Folder | Conținut |
|---|---|
| `core/` | programul pacwiz (Rust) |
| `r/`, `clients/` | clientul R și clienții pentru alte limbaje |
| `bench/` | benchmark-uri |
| `.github/workflows/` | CI: Linux, macOS și Windows pe x86 și ARM, FreeBSD, OpenBSD și NetBSD, nouă distribuții Linux (Wolfi printre ele), fuzzing, CodeQL, sanitizatoare |

Documentație: https://pacwiz.crimlab.dev

## Citing pacwiz

Folosiți butonul „Cite this repository” de pe GitHub, care afișează [CITATION.cff](../../CITATION.cff). Acesta oferă citarea pentru pacwiz și listează benchmark‑urile în secțiunea de referințe dacă utilizați rezultatele lor.

## Licență

- **Software-ul** este protejat prin drepturi de autor (c) 2026 Vansh Singh Ruhela (rootcoder007) și este licențiat sub oricare dintre [Apache License 2.0](../../LICENSE-APACHE), [BSD 3-Clause License](../../LICENSE-BSD) sau [MIT License](../../LICENSE-MIT), la alegerea dumneavoastră (SPDX: `Apache-2.0 OR BSD-3-Clause OR MIT`). Contribuțiile sunt acceptate sub toate cele trei.
- **Rezultatele și datele benchmark-ului** (`BENCH.md` și întrebările, datele și rezultatele din `bench/accuracy/` și `bench/redteam/`) sunt licențiate sub [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). Le puteți reutiliza dacă menționați „pacwiz benchmarks, © 2026 Vansh Singh Ruhela (rootcoder007)” și distribuiți ceea ce creați din ele în aceleași condiții. Vezi [bench/LICENSE.md](../../bench/LICENSE.md); `REUSE.toml` enumeră fișierele exact.
