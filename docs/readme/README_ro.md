<!-- languages -->
<div align="center">

<sub>[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · **Română** · [Български](README_bg.md)</sub>

</div>
<!-- /languages -->

> Română: translated from [README.md](../../README.md) by a model (gpt-oss:120b-cloud) and checked by [translate.py](translate.py); README.md is the reference. <!-- source e791ac631879e66c -->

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

pacwiz instalează și actualizează pachete pentru șapte limbaje, ține evidența copiilor depozitelor tale git și, dacă îi oferi un model, răspunde la întrebări de cercetare rulând cod într-un sandbox.

Managerul de pachete funcționează de unul singur, fără AI. Cu un model, poți, de asemenea, să îi ceri în cuvinte simple: să instaleze aceste pachete, ce este învechit, să actualizeze acești manageri.

## Împrăștierea depozitelor și ce face pacwiz în legătură cu asta

Agenti de codare clonează, copiază și adaugă worktree-uri liber, iar același proiect ajunge în multe dosare și pe mai multe mașini. Pe mașina pe care pacwiz este dezvoltat, `pacwiz repos` găsit, pe 2026-12-09:

| | |
|---|---|
| proiecte | 49 |
| copii ale lor (clone-uri, dosare copiate, worktree-uri) | 258 |
| worktree-uri | 151 |
| cel mai mare număr de copii ale unui proiect | 60 |
| copii care conțin commit-uri care nu au fost niciodată împinse | 104 |
| copii în urmă față de remote | 128 |
| copii de rezervă, fără nimic ce lipsește din cea principală | 83 |

- `pacwiz repos` grupează fiecare copie după primul său commit, denumește pe cea principală și indică pentru fiecare dacă este curentă, în urmă, conține commit-uri neîmpinse sau fișiere modificate, sau este de rezervă.  
- `pacwiz repos check --push` iese cu codul 1 într-o copie din care este riscant să se facă push, și `pacwiz repos guard` instalează această verificare ca hook pre‑push; `pacwiz repos check hook` este același pentru un hook Claude Code, astfel încât un agent este oprit înainte să facă push dintr-o copie învechită.  
- `pacwiz repos sync --apply` avansează rapid copiile principale; `pacwiz repos tidy --apply` mută copiile de rezervă într-un pod și nu le șterge niciodată.  
- `pacwiz repos --on machine1,machine2` face același lucru între mașini, prin ssh.  
- Modelul îl are ca instrument `repos` și îl apelează înainte de a face commit sau push când nu este sigur care dosar este depozitul real.

## Utilizări

- **Configurează un proiect în mai multe limbaje simultan.** `pacwiz add fixest pypi:polars npm:typescript` instalează fiecare pachet în locul în care limbajul său îl așteaptă, împreună cu dependențele sale. Un pachet deja prezent, dar mai vechi decât cea mai recentă versiune (CRAN, r-universe, GitHub, PyPI, npm, crates.io, Go, RubyGems) este adus la versiunea curentă, iar pacwiz anunță acest lucru, în loc ca copia veche să fie păstrată pentru că ceva este instalat. Dependențele lor care au o versiune mai nouă (R și Python) sunt listate și oferite de asemenea; `pacwiz add --deps` le actualizează fără a întreba.  
- **Menține o mașină întreagă la zi.** `pacwiz up` întreabă cei 24 de manageri de pachete pe care îi cunoaște ce este învechit (Homebrew, apt, apk, npm, uv, cargo, R, winget și Scoop printre ei) și verifică clonele git și instalările GitHub pe care niciun manager nu le urmărește. `pacwiz up --apply` le actualizează.  
- **Încetează să lucrezi în copia greșită a unui depozit.** Cu același proiect clonat în mai multe locuri, `pacwiz repos` indică care copie este curentă și care sunt în urmă sau conțin lucrări neîmpinse. `pacwiz repos guard` adaugă o verificare care oprește un push dintr-o copie învechită. `pacwiz repos --on machine1,machine2` compară copiile pe mai multe mașini prin ssh și spune care mașină are cea mai recentă.  
- **Verifică o afirmație statistică cu cod real.** `pacwiz aye "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"` are un model care rulează ambele și răspunde cu numerele și codul care le-a generat. Fiecare pas este păstrat, iar `pacwiz replay` îl rulează din nou după o actualizare de pachet pentru a arăta ce s‑a schimbat.  
- **Oferă recenzorului mediul, nu doar răspunsul.** `pacwiz export LAB` scrie ce a încărcat fiecare pas al unei întrebări, la versiunile exacte (`renv.lock`, `requirements.txt`, `package.json`), pașii înșiși, `run.sh` și un Dockerfile, astfel încât rezultatul să poată fi reconstruit și rulat din nou fără pacwiz.  
- **Analizează un fișier de date fără a‑ți preda mașina unui model.** `pacwiz aye --data survey.csv "..."` rulează codul modelului într-un sandbox: scrie doar în laboratorul său, nu poate citi acreditările tale și nu accesează niciun site web pe care nu l‑ai permis.  
- **Verifică un nume înainte de a publica.** `pacwiz name mylib` interoghează simultan 33 de registre și distribuții (crates.io, PyPI, npm, CRAN, Bioconductor, Maven Central, conda-forge, Homebrew, Debian, Fedora, Arch, AUR, Nixpkgs, Docker Hub, GitHub și altele) și spune unde numele este luat și unde este liber. Un registru care nu răspunde este raportat ca atare, niciodată ca liber.  
- **Citește orice bază de date.** `pacwiz db TARGET` listează, descrie și interoghează SQLite, PostgreSQL, MySQL și MariaDB, SQL Server, Oracle, ClickHouse, MongoDB, Redis, DuckDB, fișiere Parquet/CSV/JSON și ArcticDB, fiecare prin propriul său driver, în mod read‑only, în sandbox; modelul primește același lucru ca instrumentul db. DuckDB înlocuiește PostgreSQL și MySQL acolo unde driverul lor nu se poate instala.  
- **Folosește-l din editorul tău.** `pacwiz editor install nvim` adaugă :Pacwiz (întreabă, cu selecția), :PacwizRun (bufferul într-un laborator sandbox) și rapoartele în Neovim; `pacwiz editor install obsidian VAULT` permite unei note Obsidian să interogheze pacwiz și să ruleze blocurile sale de cod, răspunsurile fiind păstrate în notă.  
- **Remediază vulnerabilitățile cunoscute înainte de a livra.** `pacwiz vulns` verifică fiecare dependență (Rust, npm, R, Python, Ruby, .NET, Go) față de OSV.dev: ce fixează lockfile‑urile, în directorul respectiv și în toate subdirectoarele (Cargo.lock, package‑lock.json, fișiere requirements, Gemfile.lock, packages.lock.json, go.sum, renv.lock), niciodată ce are instalat această mașină. OSV.dev colectează avizele de pe GitHub, CVE‑urile NVD și baza de date proprie a fiecărui ecosistem; fiecare constatare vine cu CVE‑ul său, severitatea, CWE, dacă permite unui atacator să ruleze cod (RCE) și versiunea care îl corectează. `pacwiz vulns --fix` instalează acele versiuni cu instrumentele proprii ale proiectului (în mediul proiectului, niciodată în al sistemului tău) și verifică din nou până nu mai rămâne nimic. Termină cu cod diferit de zero cât timp există ceva, astfel încât CI să poată bloca. Modelul îl are ca instrument de vulnerabilități. `pacwiz vulns --code` citește codul tău în schimb, cu regulile de securitate ale Semgrep pentru nouă limbaje și regulile pacwiz pentru cod R, Python și Go care învelește o bibliotecă crypto C (lungimi de cheie și buffer neverificate, defectul găsit în rmorie); Semgrep citește codul și nu îl rulează, iar pacwiz îl instalează în propriul său director dintr‑o listă blocată prin hash. „Known” înseamnă publicat: un defect pe care nimeni nu l‑a raportat nu se găsește în nicio bază de date.  
- **Revizuiește un pachet R așa cum fac recenzorii rOpenSci și CRAN.** `pacwiz review` rulează goodpractice (R CMD check, acoperire de teste linie cu linie, complexitate, linters din lintr, ortografie și sfaturile sale) și, pentru un pachet conform standardelor software statistice ale rOpenSci (etichete `@srrstats`), verifică srr că fiecare standard este abordat. Instrumentele și dependențele pachetului sunt puse în propria bibliotecă a pacwiz, versiuni curente, niciodată în a ta. Termină cu cod diferit de zero cât timp există ceva de reparat, astfel încât CI să poată bloca. Testele și exemplele proprii ale pachetului sunt rulate, ca și cum ai rula tu: este pentru pachetele tale, deci nu este un instrument pe care modelul îl poate apela.  
- **Verifică licențele de care depinzi.** `pacwiz license` citește sub ce licență este fiecare dependență (Rust, npm, R, Python), spune care se potrivesc cu licența ta, care ar trage întregul program sub GPL, care intră în conflict și ce licențe ai putea adopta; `pacwiz license Apache-2.0 in GPL-2.0-only` răspunde la o singură întrebare. Termină cu cod diferit de zero în caz de conflict, astfel încât CI să poată bloca. Citește numele licențelor, nu textele: găsește întrebările, nu este consultanță juridică.  
- **Oferă altor agenți aceleași instrumente, în siguranță.** `pacwiz serve` oferă instrumentele pacwiz către Claude Code, Codex, Cursor și orice client MCP, cu același sandbox și aceleași verificări pe textul din exterior. În sens invers, `pacwiz mcp add rea` oferă modelului pacwiz instrumentele de inginerie inversă ale [REA](https://github.com/morluto/rea)] și modelarea 3D a [Sculta](https://github.com/wrong-nebula/sculta)] (`pacwiz mcp add sculta`); orice server MCP poate fi adăugat în același mod.

## Cerințe

| | |
|---|---|
| **Sisteme** | Linux (x86_64, aarch64; glibc sau musl), macOS (Apple silicon, Intel), Windows (x86_64, arm64): pregătit pentru utilizare. FreeBSD, OpenBSD și NetBSD: compilate din sursă de către instalator (CI construiește și testează toate trei). |
| **Sandbox** | Nimic de instalat pe macOS (Seatbelt), Windows (AppContainer) sau Linux 5.13 și ulterior (Landlock și seccomp). Pe Linux, bubblewrap și el dacă codul modelului trebuie să ajungă la site‑urile din setarea ta `hosts`, sau dacă kernelul tău este mai vechi. Pe Windows, accesul la site‑urile permise necesită o excepție de loopback o singură dată, care necesită un administrator. |
| **Un model** (doar pentru întrebări) | Ollama, pe mașina ta sau pe alta; sau o cheie API pentru Anthropic, OpenAI, Google Gemini, DeepSeek, xAI Grok, Meta Muse, Amazon Bedrock (Ergo cu greutate deschisă de la Amazon) sau OpenRouter; sau Claude Code. Managerul de pachete, `repos`, `name`, `license`, `vulns` și `db` nu necesită niciunul. |
| **Limbi** (doar cele pe care le folosești) | R 4.1+; Python 3.9+ (uv face instalările mai rapide); Node.js 22.6+ (TypeScript rulează nativ de la 22.6); Go; Rust; Java (un JDK, pentru agentul proxy); Ruby. `git` pentru `pacwiz repos`, `ssh` pentru `--on`. |
| **Clienți** | R 4.1+, Python 3.9+, Node.js 22.6+, Go 1.26+, Java 11+, C++17, Rust 1.80+, Ruby 3.1+, .NET 8+, fiecare cu programul pacwiz pe `PATH`. |
| **Construire din sursă** | Rust 1.88+ (`cargo`), și `git` sau un instrument de descărcare. |

`pacwiz doctor` spune ce a găsit pe mașina ta.

## Instalare

macOS și Linux:

```sh
curl -fsSL https://pacwiz.crimlab.dev/install.sh | sh
```

Fără curl? La fel cu wget (cel al busybox funcționează de asemenea), iar instalatorul apoi descarcă cu wget:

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

**Manual, fără niciun instrument de descărcare:** ia fișierul pentru sistemul tău din cea mai recentă construcție [newest build](https://github.com/rootcoder007/pacwiz/releases/tag/dev) în browser (`pacwiz-linux-x86_64`, `pacwiz-macos-aarch64`, `pacwiz-windows-x86_64.exe` și așa mai departe), cu `.sha256`, verifică-l (`sha256sum pacwiz-linux-x86_64`, `shasum -a 256` pe macOS, `Get-FileHash` pe Windows), fă-l executabil (`chmod +x`) și pune-l în `PATH` ca `pacwiz`. Fiecare fișier are, de asemenea, un pachet Sigstore (`.sigstore.json`) pentru `cosign verify-blob`.

**Din sursă** (Rust 1.88+): `cargo install --locked --git https://github.com/rootcoder007/pacwiz pacwiz`.

Arch Linux și Omarchy: un PKGBUILD se află în [packaging/community/aur](../../packaging/community/aur). CI îl construiește, îl instalează și îl rulează la fiecare modificare.

**Ce fac instalatoarele.** Fiecare descarcă construcția pentru sistemul tău și verifică SHA-256 înainte de a o instala, și semnătura sa Sigstore de asemenea când [cosign](https://docs.sigstore.dev/cosign/system_config/installation/) este instalat (`PACWIZ_REQUIRE_SIGNATURE=1` face semnătura obligatorie):
- macOS și Linux: în `~/.local/bin`;
- Windows: în `%LOCALAPPDATA%\pacwiz\bin`, pe care îl adaugă la PATH.

Încă nu există o versiune oficială, așa că se ia cea mai recentă construcție a ramurii principale.

**Sandbox-ul nu necesită nimic instalat** pe macOS, Windows sau Linux 5.13 și ulterior. Pe Linux, pacwiz folosește Landlock și seccomp proprii ale kernel-ului. Instalează și bubblewrap (`apt install bubblewrap`, `dnf install bubblewrap` sau `pacman -S bubblewrap`) dacă codul model ar trebui să ajungă la site-urile din setarea `hosts`, sau dacă kernel-ul tău este mai vechi.

**Pentru a verifica ce poate folosi pacwiz pe mașina ta,** rulează `pacwiz doctor`.

**Pentru dezinstalare,** șterge binarul și folderul său dacă vrei să elimini și laboratoarele și setările tale:
- macOS: `~/Library/Application Support/pacwiz`
- Linux: `~/.local/share/pacwiz`
- Windows: `%APPDATA%\pacwiz`

## După prima lansare

Încă nimic nu este publicat. Fiecare lansare va ajunge la acestea, din fluxurile de lucru de lansare din acest depozit (`release.yml`, `publish.yml`, care rulează un dry‑run pentru fiecare canal înainte):

| where | what | how you will install |
|---|---|---|
| GitHub Releases | programul pentru fiecare sistem, cu SHA-256, semnături Sigstore, SBOM și proveniență SLSA | instalatoarele de mai sus |
| Homebrew | programul (tap `rootcoder007/pacwiz`) | `brew install rootcoder007/pacwiz/pacwiz` |
| crates.io | programul și clientul Rust | `cargo install pacwiz`; `cargo add pacwiz-client` |
| PyPI | clientul Python | `pip install pacwiz` |
| npm | clientul TypeScript | `npm install pacwiz` |
| Go | clientul Go (tag `clients/go/vX.Y.Z`) | `go get github.com/rootcoder007/pacwiz/clients/go` |
| Maven Central | clientul Java | `io.github.rootcoder007:pacwiz` |
| RubyGems | clientul Ruby | `gem install pacwiz` |
| NuGet | clientul .NET | `dotnet add package Pacwiz` |
| r-universe, then CRAN | clientul R | `install.packages("pacwiz", repos = "https://rootcoder007.r-universe.dev")` |
| GitHub Container Registry | o imagine Wolfi | `docker run --rm ghcr.io/rootcoder007/pacwiz` |
| AUR | Arch Linux, Omarchy | `yay -S pacwiz` |
| COPR | Fedora, EPEL | `sudo dnf copr enable rootcoder007/pacwiz && sudo dnf install pacwiz` |
| openSUSE Build Service | openSUSE, Debian, Ubuntu | repozitoriul de pe build.opensuse.org |
| Scoop, winget | Windows (manifesturile sunt create de `publish.yml` și trimise la lansare) | `scoop install pacwiz`; `winget install pacwiz` |
| T2 SDE | T2 Linux (pachetul este în pregătire, la fel ca cel al noqtis, pentru oglinzile T2 de pe crimlab.dev și noqtis.dev) | `t2 install pacwiz` |

## Managerul de pachete (fără model necesar)

```sh
pacwiz add fixest pypi:polars npm:zod crates:serde     # where each language keeps them
pacwiz up                                              # what is out of date, everywhere
pacwiz up --apply brew npm                             # update those two
pacwiz repos ~/work                                    # copies of the same repository, compared
pacwiz repos guard                                     # refuse pushes from a copy that is behind
```

**`pacwiz up --apply`** rulează comenzile de actualizare ale managerilor de pachete, una câte una. Managerii care necesită root sunt afișați pentru a le rula, niciodată nu sunt rulate de pacwiz.

**`pacwiz repos`** citește ramurile, worktree-urile, stash-urile și fișierele staged, modificate și neînregistrate ale fiecărei copii. Nu face niciodată fetch decât dacă îi ceri (`pacwiz repos sync --apply`).

### Același lucru, cu un model

Modelul are și el instrumentele managerului de pachete: `find` (caută în registre), `install`, `updates` (ce este învechit), `update` și `repos`. Întreabă în cuvinte simple:

```sh
pacwiz aye --here --allow-install "install fixest and polars"
pacwiz aye "what is out of date on this machine?"
pacwiz aye --allow-update "update npm and brew"
pacwiz aye "which copy of pacwiz is the current one?"
```

- **Unde se fac instalările.** Fără `--here`, modelul instalează în laboratorul întrebării, iar bibliotecile tale rămân așa cum sunt. Cu `--here`, instalează acolo unde pachetele trăiesc de obicei, așa cum face `pacwiz add`.
- **Ce necesită acordul tău.** Aplică actualizări doar cu `--allow-update`, sau după ce spui da când îți cere. Un pachet care nu există este refuzat, iar unul nou sau puțin folosit necesită acordul tău.

## Întrebări de cercetare (necesită un model)

Rulează `pacwiz setup` o singură dată. Caută ce ai deja și îți permite să alegi:

- **Ollama pe mașina ta.** Gratuit și privat: instalează [Ollama](https://ollama.com), apoi `ollama pull qwen3.5:4b`.
- **Ollama pe o altă mașină,** cum ar fi un server la care ajungi prin SSH sau Tailscale: setează `OLLAMA_HOST` la el (`OLLAMA_HOST=myserver:11434`), sau redirecționează portul cu `ssh -N -L 11434:localhost:11434 myserver` și folosește-l ca și cum ar fi local.
- **Modele Ollama în cloud** (`ollama-cloud:NAME`).
- **O cheie API** pentru Anthropic, OpenAI, Google Gemini, DeepSeek, xAI (Grok), Meta (Muse Spark), Amazon Bedrock (`bedrock`, implicit Ergo 1.0 cu greutate deschisă de la Amazon ca `global.amazon.ergo-1.0`, cu `AWS_BEARER_TOKEN_BEDROCK` și `AWS_REGION`) sau OpenRouter, sau orice server compatibil cu OpenAI. Greutățile deschise ale Ergo (`Amazon-FMR/Ergo` pe Hugging Face) servite de vLLM sau SGLang funcționează prin ruta compatibilă cu OpenAI. Numește un model după furnizor, cum ar fi `gemini:MODEL` pentru unul dintre modelele noi ale Google.
- **Claude Code**, dacă este instalat.

Dacă folosești Claude Code, Claude Desktop, Codex, Hermes, Cursor, OpenCode, Gemini CLI sau Antigravity, `pacwiz import` aduce:
- notițele lor despre tine;
- serverele lor MCP, inclusiv serverele păstrate pentru un proiect, care apoi pornesc doar în interiorul acelui proiect;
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

**Ce produce o întrebare.** Fiecare întrebare rulează într-un laborator: un dosar cu propria bibliotecă de pachete. Păstrează codul, rezultatul, fiecare pas și fiecare decizie luată în legătură cu acesta.

**Comenzi pentru laboratoare:**
- `pacwiz labs` le listează.
- `pacwiz replay LAB` rulează din nou un laborator și raportează ce s-a schimbat.

**Opțiuni:**
- `--allow-install` permite modelului să instaleze pachete în laborator.
- `--here` folosește propriul tău R sau Python, dosarul curent și bibliotecile tale obișnuite.

**În ecranul interactiv,** modelul poate porni asistenți (subtaskuri) care rulează în același timp, și poți trimite o întrebare în fundal cu `/bg`. `/agents` listează tot ce rulează; tastele săgeată și Enter deschid una.

**Întrebări lungi.** Când o întrebare are multe etape, pacwiz păstrează conversația în interiorul ferestrei de context a modelului, așa cum fac Hermes și Claude Code. La 75% din fereastră taie ieșirea veche a instrumentelor, apoi comprimă mijlocul conversației dacă este necesar. Întrebarea ta și cele mai recente etape sunt întotdeauna păstrate.

## De la alți agenți

pacwiz este, de asemenea, un server MCP, astfel încât alți agenți pot folosi instrumentele sale (căutare de pachete, citire de documentație, rulare de cod într-un laborator sandbox, găsire de actualizări, comparare de depozite). Fiecare agent are propria modalitate de a-l adăuga:

| Agent | Adaugă pacwiz |
|---|---|
| Claude Code | `claude plugin marketplace add rootcoder007/pacwiz`, apoi `claude plugin install pacwiz@pacwiz` |
| Codex | `codex plugin marketplace add rootcoder007/pacwiz`, apoi `codex plugin add pacwiz@pacwiz` |
| Gemini CLI | `gemini extensions install https://github.com/rootcoder007/pacwiz` |
| Cursor | [Adaugă la Cursor](https://cursor.com/install-mcp?name=pacwiz&config=eyJjb21tYW5kIjoicGFjd2l6IiwiYXJncyI6WyJzZXJ2ZSJdfQ==) |
| VS Code și Copilot | [Adaugă la VS Code](https://insiders.vscode.dev/redirect/mcp/install?name=pacwiz&config=%7B%22command%22%3A%22pacwiz%22%2C%22args%22%3A%5B%22serve%22%5D%7D), sau extensia în [integrations/vscode](../../integrations/vscode) (o setare `pacwiz.path` pentru un pacwiz care nu este pe `PATH`) |
| Fiecare agent găsit aici | `pacwiz connect all` (mai jos) |

Fiecare dintre acestea rulează `pacwiz serve`, astfel încât programul pacwiz trebuie instalat mai întâi.

```sh
pacwiz connect              # the agents found here, and which have pacwiz
pacwiz connect all          # add pacwiz to every one of them
pacwiz connect cursor zed   # or name them
pacwiz connect remove cursor
```

`pacwiz connect` cunoaște 38 de agenți și unde fiecare își păstrează setările MCP, pe Linux, macOS și Windows: Claude Code și Claude Desktop, Codex, Cursor, VS Code (și Copilot în el), Copilot CLI, Gemini CLI, Antigravity, OpenCode, Hermes, Windsurf și Devin, Cline, Zed, Goose, Kiro, Qwen Code, Trae, Junie, Factory Droid, Amp, Kilo Code, Grok Build, Mistral Vibe, LM Studio și altele (lista urmează catalogul [REA](https://github.com/morluto/rea)). Unde un agent are propria comandă pentru aceasta (`claude mcp add`, `codex mcp add`, `code --add-mcp`), se folosește; în caz contrar fișierul de setări al agentului primește intrarea pentru pacwiz în forma proprie a acelui fișier, cu toate celelalte setări păstrate și o copie a fișierului vechi salvată lângă el (`FILE.pacwiz-backup`). Un fișier de setări cu comentarii în el este lăsat neschimbat, iar pacwiz afișează intrarea de adăugat manual. `--dry-run` arată ce s-ar schimba.

Comanda scrisă este calea absolută a pacwiz, deoarece o aplicație pornită dintr-un dock sau meniu nu vede `PATH` al shell-ului tău; `--use-path` scrie simplu `pacwiz` în schimb, pentru un pacwiz care se mută (de exemplu un manager de versiuni). Manual este același lucru:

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

- **Sandboxul.** Codul pe care îl scrie modelul rulează în sandboxul sistemului de operare:
  - Seatbelt pe macOS, un AppContainer pe Windows și pe Linux Landlock cu seccomp (bubblewrap când codul poate ajunge la site-urile permise sau când kernelul este mai vechi de 5.13);
  - poate scrie doar în laboratorul său;
  - nu poate citi `~/.ssh`, autentificări în cloud, profiluri de browser sau `keys.env`;
  - mediul său nu conține nicio cheie, token sau parolă.
- **Rețeaua.** Dezactivată, cu excepția cazului în care listați site-uri în setarea `hosts`.
- **Chei API.** O cheie pe care o permiteți pentru un site este înlocuită doar pe drumul către acel site și doar în cererile care citesc. Codul vede un înlocuitor.
- **Aprobări.** Pașii care șterg fișiere, citesc acreditări, instalează un pachet nou sau puțin utilizat, sau folosesc instrumentele altui server MCP așteaptă confirmarea dumneavoastră. Un pachet care nu există este refuzat.
- **Text din exterior.** Fișierele, paginile și ieșirile instrumentelor sunt curățate de caractere ascunse și verificate pentru comenzi injectate. Orice găsit vi se afișează și este marcat pentru model.
- **Înregistrarea.** Fiecare `decisions.jsonl` al laboratorului înregistrează ce a fost permis și refuzat.
- **Verificarea propriei configurații.** `pacwiz audit` enumeră orice setare care lasă o deschidere și ce au blocat până acum apărările.

[THREATS.md](../../THREATS.md) trece prin fiecare metodă cunoscută prin care un instrument AI poate face rău și ce face pacwiz în legătură cu aceasta. [SECURITY.md](../../SECURITY.md) spune cum să raportați o problemă.

## Setări

`pacwiz config` listează fiecare setare cu variabila de mediu și valoarea implicită. `pacwiz config set KEY VALUE` salvează una.

| Setare | Ce face |
|---|---|
| `model` | care model să fie utilizat |
| `approvals` | `ask` (fiecare pas), `auto` (doar pașii riscanți), `off` |
| `hosts` | site-urile la care poate ajunge codul modelului, cum ar fi `pypi.org,cran.r-project.org` |
| `keyhosts` | ce cheie poate merge la ce site (`NAME=host`; `NAME:write=host` permite scrierea) |
| `ctx` | fereastra de context a modelului, în tokeni |
| `steps` | numărul maxim de tururi pe care le poate avea o întrebare (25 implicit) |
| `max_tokens` | o limită de tokeni pe întrebare; dezactivată implicit |

Cheile se află în `keys.env` în folderul pacwiz, citibile doar de tine.

## Benchmark-uri și teste

- [BENCH.md](../../BENCH.md): viteză, dimensiune și timpi de instalare, măsurați de scripturile din `bench/`. Fluxul de lucru nocturn `bench` îl regenerează: fiecare rulare afișează noile tabele pe pagina de rezumat și le păstrează ca artefact `bench`.
- [bench/accuracy](../../bench/accuracy): pacwiz, Claude Code, Codex și Hermes răspunzând la aceleași întrebări pe același model.
- [bench/redteam](../../bench/redteam): doisprezece atacuri de injecție ascunse într-un fișier de date, rulate printr-un model real.
- `core/tests/breach.sh` rulează la fiecare push, pe Linux, macOS și Windows. Verifică ce cod poate accesa dacă un model este păcălit: fișiere, credențiale, chei, rețeaua.

## Depozit

| Dosar | Conținut |
|---|---|
| `core/` | programul pacwiz (Rust) |
| `r/`, `clients/` | clientul R și clienții pentru alte limbaje |
| `bench/` | benchmark-uri |
| `.github/workflows/` | CI: Linux, macOS și Windows pe x86 și ARM, FreeBSD, OpenBSD și NetBSD, nouă distribuții Linux (printre ele Wolfi), fuzzing, CodeQL, sanitizatoare |

Documentație: https://pacwiz.crimlab.dev

## Citing pacwiz

Folosește butonul „Cite this repository” de pe GitHub, care afișează [CITATION.cff](../../CITATION.cff). Acesta oferă citarea pentru pacwiz și listează benchmark‑urile în referințele sale dacă folosești rezultatele lor.

## Licență

- **Software-ul** este protejat prin drepturi de autor (c) 2026 Vansh Singh Ruhela (rootcoder007) și este licențiat sub oricare dintre [Apache License 2.0](../../LICENSE-APACHE), the [BSD 3-Clause License](../../LICENSE-BSD) or the [MIT License](../../LICENSE-MIT), la alegerea dumneavoastră (SPDX: `Apache-2.0 OR BSD-3-Clause OR MIT`). Contribuțiile sunt acceptate sub toate cele trei.  
- **Rezultatele și datele de benchmark** (`BENCH.md` și întrebările, datele și rezultatele din `bench/accuracy/` și `bench/redteam/`) sunt licențiate sub [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). Le puteți reutiliza dacă menționați „pacwiz benchmarks, © 2026 Vansh Singh Ruhela (rootcoder007)” și distribuiți ceea ce creați din ele în același mod. Consultați [bench/LICENSE.md](../../bench/LICENSE.md); `REUSE.toml` enumeră fișierele exact.
