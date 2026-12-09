<!-- languages -->
<div align="center">

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · **Deutsch** · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md) · [Български](README_bg.md)

</div>
<!-- /languages -->

> Deutsch: translated from [README.md](../../README.md) by a model (gpt-oss:120b-cloud) and checked by [translate.py](translate.py); README.md is the reference. <!-- source bdf8150fdd22c509 -->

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

pacwiz installiert und aktualisiert Pakete für sieben Sprachen, verfolgt die Kopien Ihrer Git‑Repositories und, wenn Sie ihm ein Modell geben, beantwortet Forschungsfragen, indem es Code in einer Sandbox ausführt.

Der Paketmanager funktioniert eigenständig, ohne KI. Mit einem Modell können Sie ihn auch in einfachen Worten anweisen: Installieren Sie diese Pakete, was ist veraltet, aktualisieren Sie diese Manager.

## Repository‑Ausbreitung und was pacwiz dagegen tut

Coding agents klonen, kopieren und fügen Worktrees frei hinzu, und dasselbe Projekt landet in vielen Ordnern und auf mehreren Rechnern. Auf dem Laptop, auf dem pacwiz entwickelt wird, wurde `pacwiz repos` am 2026‑12‑09 gefunden:

| | |
|---|---|
| Projekte | 49 |
| Kopien davon (Klone, kopierte Ordner, Worktrees) | 258 |
| Worktrees | 151 |
| die meisten Kopien eines Projekts | 60 |
| Kopien mit Commits, die nie gepusht wurden | 104 |
| Kopien, die hinter ihrem Remote zurückliegen | 128 |
| Überschüssige Kopien, die nichts enthalten, was das Hauptprojekt nicht hat | 83 |

- `pacwiz repos` gruppiert jede Kopie nach ihrem ersten Commit, benennt die Hauptkopie und gibt für jede an, ob sie aktuell, veraltet, unpushed Commits oder geänderte Dateien enthält oder überschüssig ist.  
- `pacwiz repos check --push` beendet mit Status 1 in einer Kopie, von der aus das Pushen riskant ist, und `pacwiz repos guard` installiert diese Prüfung als pre‑push‑Hook; `pacwiz repos check hook` ist dasselbe für einen Claude‑Code‑Hook, sodass ein Agent gestoppt wird, bevor er von einer veralteten Kopie pusht.  
- `pacwiz repos sync --apply` führt Fast‑Forwards bei Hauptkopien durch; `pacwiz repos tidy --apply` verschiebt überschüssige Kopien in einen Dachboden und löscht sie nie.  
- `pacwiz repos --on laptop,server` erledigt dasselbe über Maschinen hinweg, per SSH.  
- Das Modell hat es als `repos`‑Werkzeug und ruft es vor dem Committen oder Pushen auf, wenn unklar ist, welcher Ordner das eigentliche Repository ist.

## Verwendungszwecke

- **Ein Projekt gleichzeitig in mehreren Sprachen einrichten.** `pacwiz add fixest pypi:polars npm:typescript` installiert jedes Paket dort, wo die jeweilige Sprache es erwartet, zusammen mit seinen Abhängigkeiten.
- **Eine ganze Maschine auf dem neuesten Stand halten.** `pacwiz up` fragt die 24 bekannten Paketmanager, was veraltet ist (darunter Homebrew, apt, apk, npm, uv, cargo, R, winget und Scoop) und prüft die Git‑Klone und GitHub‑Installationen, die kein Manager verfolgt. `pacwiz up --apply` aktualisiert sie.
- **Verhindern, in der falschen Kopie eines Repositories zu arbeiten.** Wenn dasselbe Projekt an mehreren Stellen geklont ist, sagt `pacwiz repos`, welche Kopie aktuell ist und welche hinterherhinkt oder nicht‑gepushte Arbeit enthält. `pacwiz repos guard` fügt eine Prüfung hinzu, die einen Push aus einer veralteten Kopie verhindert. `pacwiz repos --on laptop,server` vergleicht die Kopien auf mehreren Maschinen über SSH und gibt an, welche Maschine die neueste hat.
- **Eine statistische Behauptung mit echtem Code prüfen.** `pacwiz aye "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"` lässt ein Modell beides ausführen und liefert die Zahlen sowie den Code, der sie erzeugt hat. Jeder Schritt wird gespeichert, und `pacwiz replay` führt es nach einem Paket‑Update erneut aus, um zu zeigen, was sich geändert hat.
- **Dem Gutachter die Umgebung übergeben, nicht nur die Antwort.** `pacwiz export LAB` schreibt, welche Schritte einer Frage geladen wurden, mit den genauen Versionen (`renv.lock`, `requirements.txt`, `package.json`), die Schritte selbst, `run.sh` und eine Dockerfile, sodass das Ergebnis ohne pacwiz neu aufgebaut und erneut ausgeführt werden kann.
- **Eine Datendatei analysieren, ohne dem Modell Zugriff auf Ihre Maschine zu geben.** `pacwiz aye --data survey.csv "..."` führt den Code des Modells in einer Sandbox aus: Es schreibt nur in sein Labor, kann Ihre Zugangsdaten nicht lesen und greift keine Websites an, die Sie nicht erlaubt haben.
- **Einen Namen prüfen, bevor Sie veröffentlichen.** `pacwiz name mylib` fragt gleichzeitig 33 Registries und Distributionssysteme (crates.io, PyPI, npm, CRAN, Bioconductor, Maven Central, conda-forge, Homebrew, Debian, Fedora, Arch, das AUR, Nixpkgs, Docker Hub, GitHub und mehr) und gibt an, wo der Name bereits vergeben und wo er frei ist. Eine Registry, die nicht antwortet, wird als solche gemeldet, niemals als frei.
- **Jede Datenbank lesen.** `pacwiz db TARGET` listet, beschreibt und fragt SQLite, PostgreSQL, MySQL und MariaDB, SQL Server, Oracle, ClickHouse, MongoDB, Redis, DuckDB, Parquet/CSV/JSON‑Dateien und ArcticDB ab, jeweils über den eigenen Treiber, schreibgeschützt, in der Sandbox; das Modell erhält dasselbe wie das DB‑Tool. DuckDB ersetzt PostgreSQL und MySQL, wenn deren Treiber nicht installiert werden können.
- **Aus dem Editor verwenden.** `pacwiz editor install nvim` fügt Neovim :Pacwiz (fragen, mit Auswahl), :PacwizRun (den Puffer in einem sandboxed Lab) und die Berichte hinzu; `pacwiz editor install obsidian VAULT` ermöglicht es einer Obsidian‑Notiz, pacwiz zu fragen und ihre Code‑Blöcke auszuführen, wobei die Antworten in der Notiz gespeichert werden.
- **Bekannte Schwachstellen vor dem Versand beheben.** `pacwiz vulns` prüft jede Abhängigkeit (Rust, npm, R, Python, Go) gegen OSV.dev, das GitHub‑Advisories, die NVD‑CVEs und die jeweiligen Ökosystem‑Datenbanken sammelt, und meldet jede mit ihrer CVE, Schweregrad, CWE, ob sie einem Angreifer das Ausführen von Code ermöglicht (RCE) und der Version, die sie behebt. `pacwiz vulns --fix` installiert diese Versionen mit den eigenen Werkzeugen des Projekts (in die Projektumgebung, nie in Ihr System) und prüft erneut, bis nichts mehr übrig ist. Es beendet sich mit einem Nicht‑Null‑Status, solange noch eine Schwachstelle vorhanden ist, sodass CI darauf reagieren kann; das Modell hat es als vulns‑Tool. Bekannt bedeutet veröffentlicht: ein Fehler, den niemand gemeldet hat, ist in keiner Datenbank enthalten.
- **Die Lizenzen, von denen Sie abhängen, prüfen.** `pacwiz license` liest, unter welcher Lizenz jede Abhängigkeit steht (Rust, npm, R, Python), sagt, welche zu Ihrer Lizenz passen, welche das gesamte Programm unter die GPL stellen würden, welche Konflikte verursachen und welche Lizenzen Sie übernehmen könnten; `pacwiz license Apache-2.0 in GPL-2.0-only` beantwortet eine Frage. Es beendet sich mit einem Nicht‑Null‑Status bei einem Konflikt, sodass CI darauf reagieren kann. Es liest Lizenznamen, nicht die Texte: es findet die Fragen, es ist keine Rechtsberatung.
- **Anderen Agenten dieselben Werkzeuge sicher bereitstellen.** `pacwiz serve` bietet pacwiz‑Werkzeuge Claude Code, Codex, Cursor und jedem MCP‑Client an, mit derselben Sandbox und denselben Prüfungen für externen Text. Umgekehrt gibt `pacwiz mcp add rea` dem pacwiz‑Modell [REA](https://github.com/morluto/rea)'s Reverse‑Engineering‑Werkzeuge und `pacwiz mcp add sculta` [Sculta](https://github.com/wrong-nebula/sculta)'s 3D‑Modellierung; jeder MCP‑Server kann auf dieselbe Weise hinzugefügt werden.

## Anforderungen

| | |
|---|---|
| **Systeme** | Linux (x86_64, aarch64; glibc oder musl), macOS (Apple silicon, Intel), Windows (x86_64, arm64): fertig gebaut. FreeBSD, OpenBSD und NetBSD: aus dem Quellcode vom Installer gebaut (CI builds and tests all three). |
| **Sandbox** | Nichts zu installieren unter macOS (Seatbelt), Windows (AppContainer) oder Linux 5.13 und neuer (Landlock und seccomp). Unter Linux ebenfalls bubblewrap, falls der Modellcode die Sites in Ihrer `hosts`‑Einstellung erreichen soll oder Ihr Kernel älter ist. Unter Windows erfordert das Erreichen erlaubter Sites eine einmalige Loopback‑Ausnahme, die einen Administrator benötigt. |
| **Ein Modell** (nur für Fragen) | Ollama, auf Ihrem Rechner oder einem anderen; oder ein API‑Schlüssel für Anthropic, OpenAI, Google Gemini, DeepSeek, xAI Grok, Meta Muse oder OpenRouter; oder Claude Code. Der Paket‑Manager, `repos`, `name`, `license`, `vulns` und `db` benötigt keinen. |
| **Sprachen** (nur die, die Sie verwenden) | R 4.1+; Python 3.9+ (uv macht Installationen schneller); Node.js 22.6+ (TypeScript läuft nativ ab 22.6); Go; Rust; Java (ein JDK, für den Proxy‑Agent); Ruby. `git` für `pacwiz repos`, `ssh` für `--on`. |
| **Clients** | R 4.1+, Python 3.9+, Node.js 22.6+, Go 1.26+, Java 11+, C++17, Rust 1.80+, Ruby 3.1+, .NET 8+, jeweils mit dem pacwiz‑Programm auf `PATH`. |
| **Aus dem Quellcode bauen** | Rust 1.88+ (`cargo`) und `git` oder ein Download‑Tool. |

`pacwiz doctor` sagt, was es auf Ihrem Rechner gefunden hat.

## Installation

macOS und Linux:

```sh
curl -fsSL https://pacwiz.crimlab.dev/install.sh | sh
```

Kein curl? Das Gleiche mit wget (busybox funktioniert ebenfalls), und der Installer lädt dann mit wget herunter:

```sh
wget -qO- https://pacwiz.crimlab.dev/install.sh | sh
```

Windows (PowerShell):

```powershell
irm https://pacwiz.crimlab.dev/install.ps1 | iex
```

Von `cmd`, oder wenn Skripte nicht aus einer Pipe ausgeführt werden können (`curl.exe` ist seit Windows 10 und später enthalten):

```bat
curl.exe -fsSLo install.ps1 https://pacwiz.crimlab.dev/install.ps1
powershell -ExecutionPolicy Bypass -File install.ps1
```

**Von Hand, ohne irgendein Download‑Tool:** Holen Sie sich die Datei für Ihr System aus dem [neuesten Build](https://github.com/rootcoder007/pacwiz/releases/tag/dev) in einem Browser (`pacwiz-linux-x86_64`, `pacwiz-macos-aarch64`, `pacwiz-windows-x86_64.exe` usw.), mit seiner `.sha256`, prüfen Sie sie (`sha256sum pacwiz-linux-x86_64`, `shasum -a 256` auf macOS, `Get-FileHash` auf Windows), machen Sie sie ausführbar (`chmod +x`) und legen Sie sie in Ihrem `PATH` als `pacwiz` ab. Jede Datei hat außerdem ein Sigstore‑Bundle (`.sigstore.json`) für `cosign verify-blob`.

**Aus dem Quellcode** (Rust 1.88+): `cargo install --locked --git https://github.com/rootcoder007/pacwiz pacwiz`.

Arch Linux und Omarchy: Ein PKGBUILD befindet sich in [packaging/community/aur](../../packaging/community/aur). CI baut es, installiert es und führt es bei jeder Änderung aus.

**Was die Installer tun.** Jeder lädt das Build für Ihr System herunter und prüft dessen SHA‑256, bevor er es installiert:
- macOS und Linux: nach `~/.local/bin`;
- Windows: nach `%LOCALAPPDATA%\pacwiz\bin`, das zu Ihrem PATH hinzugefügt wird.

Es gibt noch kein Release, daher wird das neueste Build des Haupt‑Branches verwendet.

**Die Sandbox benötigt nichts installiert** auf macOS, Windows oder Linux 5.13 und neuer. Unter Linux verwendet pacwiz das eigene Landlock‑ und seccomp‑System des Kernels. Installieren Sie auch bubblewrap (`apt install bubblewrap`, `dnf install bubblewrap` oder `pacman -S bubblewrap`), wenn Modellcode die Sites in Ihrer `hosts`‑Einstellung erreichen soll oder wenn Ihr Kernel älter ist.

**Um zu prüfen, was pacwiz auf Ihrer Maschine verwenden kann,** führen Sie `pacwiz doctor` aus.

**Zum Deinstallieren** löschen Sie die Binärdatei und ggf. den Ordner, wenn Sie Ihre Labs und Einstellungen ebenfalls entfernen möchten:
- macOS: `~/Library/Application Support/pacwiz`
- Linux: `~/.local/share/pacwiz`
- Windows: `%APPDATA%\pacwiz`

## Nach der ersten Veröffentlichung

Nichts ist noch veröffentlicht. Jede Veröffentlichung wird zu diesen gehen, aus den Release‑Workflows in diesem Repository (`release.yml`, `publish.yml`, die jeden Kanal vorher im Trockenlauf testen):

| wo | was | wie Sie installieren |
|---|---|---|
| GitHub Releases | das Programm für jedes System, mit SHA‑256, Sigstore‑Signaturen, SBOM und SLSA‑Provenienz | die oben genannten Installer |
| Homebrew | das Programm (tap `rootcoder007/pacwiz`) | `brew install rootcoder007/pacwiz/pacwiz` |
| crates.io | das Programm und der Rust‑Client | `cargo install pacwiz`; `cargo add pacwiz-client` |
| PyPI | der Python‑Client | `pip install pacwiz` |
| npm | der TypeScript‑Client | `npm install pacwiz` |
| Go | der Go‑Client (Tag `clients/go/vX.Y.Z`) | `go get github.com/rootcoder007/pacwiz/clients/go` |
| Maven Central | der Java‑Client | `io.github.rootcoder007:pacwiz` |
| RubyGems | der Ruby‑Client | `gem install pacwiz` |
| NuGet | der .NET‑Client | `dotnet add package Pacwiz` |
| r‑universe, then CRAN | der R‑Client | `install.packages("pacwiz", repos = "https://rootcoder007.r-universe.dev")` |
| GitHub Container Registry | ein Wolfi‑Image | `docker run --rm ghcr.io/rootcoder007/pacwiz` |
| AUR | Arch Linux, Omarchy | `yay -S pacwiz` |
| COPR | Fedora, EPEL | `sudo dnf copr enable rootcoder007/pacwiz && sudo dnf install pacwiz` |
| openSUSE Build Service | openSUSE, Debian, Ubuntu | das Repository auf build.opensuse.org |
| Scoop, winget | Windows (die Manifeste werden von `publish.yml` erstellt und bei Veröffentlichung gesendet) | `scoop install pacwiz`; `winget install pacwiz` |
| T2 SDE | T2 Linux (das Paket wird vorbereitet, wie das von noqtis, für die T2‑Mirror auf crimlab.dev und noqtis.dev) | `t2 install pacwiz` |

## Der Paketmanager (kein Modell nötig)

```sh
pacwiz add fixest pypi:polars npm:zod crates:serde     # where each language keeps them
pacwiz up                                              # what is out of date, everywhere
pacwiz up --apply brew npm                             # update those two
pacwiz repos ~/work                                    # copies of the same repository, compared
pacwiz repos guard                                     # refuse pushes from a copy that is behind
```

**`pacwiz up --apply`** führt die eigenen Update‑Befehle der Paketmanager aus, jeweils einzeln. Manager, die Root benötigen, werden für dich ausgegeben, damit du sie ausführst, aber nie von pacwiz ausgeführt.

**`pacwiz repos`** liest die Branches, Worktrees, Stashes und die gestagten, geänderten und nicht verfolgten Dateien jeder Kopie. Es holt nie etwas nach, es sei denn, du bittest darum (`pacwiz repos sync --apply`).

### Das Gleiche, mit einem Modell

Das Modell hat ebenfalls die Werkzeuge des Paketmanagers: `find` (die Registries durchsuchen), `install`, `updates` (was veraltet ist), `update` und `repos`. Frage in einfachen Worten:

```sh
pacwiz aye --here --allow-install "install fixest and polars"
pacwiz aye "what is out of date on this machine?"
pacwiz aye --allow-update "update npm and brew"
pacwiz aye "which copy of pacwiz is the current one?"
```

- **Wo Installationen hingehen.** Ohne `--here` installiert das Modell im Labor der Frage, und deine eigenen Bibliotheken bleiben unverändert. Mit `--here` installiert es dort, wo Pakete üblicherweise liegen, wie `pacwiz add` es tut.
- **Was deine Zustimmung erfordert.** Es führt Updates nur mit `--allow-update` aus, oder nachdem du bei der Nachfrage „Ja“ gesagt hast. Ein nicht existierendes Paket wird abgelehnt, und ein neues oder selten genutztes Paket benötigt deine Zustimmung.

## Forschungsfragen (benötigt ein Modell)

Führen Sie `pacwiz setup` einmal aus. Es sucht nach dem, was Sie bereits haben, und lässt Sie wählen:

- **Ollama auf Ihrem Rechner.** Kostenlos und privat: installieren Sie [Ollama](https://ollama.com), dann `ollama pull qwen3.5:4b`.
- **Ollama auf einem anderen Rechner,** z. B. einem Server, den Sie per SSH oder Tailscale erreichen: setzen Sie `OLLAMA_HOST` darauf (`OLLAMA_HOST=myserver:11434`), oder leiten Sie den Port mit `ssh -N -L 11434:localhost:11434 myserver` weiter und nutzen Sie ihn, als wäre er lokal.
- **Ollama‑Cloud‑Modelle** (`ollama-cloud:NAME`).
- **Ein API‑Schlüssel** für Anthropic, OpenAI, Google Gemini, DeepSeek, xAI (Grok), Meta (Muse Spark) oder OpenRouter, oder irgendeinen OpenAI‑kompatiblen Server. Benennen Sie ein Modell nach dem Anbieter, z. B. `gemini:MODEL` für eines von Googles neueren Modellen.
- **Claude Code**, falls es installiert ist.

Wenn Sie Claude Code, Claude Desktop, Codex, Hermes, Cursor, OpenCode, Gemini CLI oder Antigravity verwenden, bringt `pacwiz import` Folgendes mit:
- ihre Notizen über Sie;
- ihre MCP‑Server, einschließlich Server, die für ein Projekt behalten werden und dann nur innerhalb dieses Projekts starten;
- ihre API‑Schlüssel;
- ihr Modell.

pacwiz bietet dies beim ersten Öffnen an und erwähnt später alles Neue.

Dann fragen Sie:

```sh
pacwiz aye "Do lm() and glm() give the same coefficient for wt in mpg ~ wt on mtcars?"
pacwiz aye --data sales.csv "Which region grew fastest last year?"
pacwiz aye --allow-install "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"
pacwiz                     # the interactive screen: one question after another
```

**Was eine Frage erzeugt.** Jede Frage läuft in einem Lab: einem Ordner mit eigener Paketbibliothek. Sie speichert den Code, die Ausgabe, jeden Schritt und jede Entscheidung, die darüber getroffen wurde.

**Befehle für Labs:**
- `pacwiz labs` listet sie auf.
- `pacwiz replay LAB` führt ein Lab erneut aus und berichtet, was sich geändert hat.

**Optionen:**
- `--allow-install` lässt das Modell Pakete im Lab installieren.
- `--here` verwendet Ihr eigenes R oder Python, den aktuellen Ordner und Ihre üblichen Bibliotheken.

**Im interaktiven Bildschirm** kann das Modell Helfer (Unteraufgaben) starten, die gleichzeitig laufen, und Sie können eine Frage mit `/bg` in den Hintergrund senden. `/agents` listet alles Laufende auf; Pfeiltasten und Enter öffnen eines.

**Lange Fragen.** Wenn eine Frage viele Schritte hat, behält pacwiz das Gespräch innerhalb des Kontextfensters des Modells, wie Hermes und Claude Code es tun. Bei 75 % des Fensters werden alte Tool‑Ausgaben gekürzt, dann wird der Mittelteil des Gesprächs bei Bedarf komprimiert. Ihre Frage und die neuesten Schritte werden immer behalten.

## Von anderen Agenten

pacwiz ist auch ein MCP-Server, sodass andere Agenten seine Werkzeuge nutzen können (Pakete suchen, Dokumentation lesen, Code in einem sandboxed Labor ausführen, Updates finden, Repositories vergleichen):

```sh
pacwiz connect              # the agents found here, and which have pacwiz
pacwiz connect all          # add pacwiz to every one of them
pacwiz connect cursor zed   # or name them
pacwiz connect remove cursor
```

`pacwiz connect` kennt 38 Agenten und wo jeder seine MCP‑Einstellungen speichert, auf Linux, macOS und Windows: Claude Code und Claude Desktop, Codex, Cursor, VS Code (und Copilot darin), das Copilot CLI, Gemini CLI, Antigravity, OpenCode, Hermes, Windsurf und Devin, Cline, Zed, Goose, Kiro, Qwen Code, Trae, Junie, Factory Droid, Amp, Kilo Code, Grok Build, Mistral Vibe, LM Studio und mehr (die Liste folgt dem Katalog von REA](https://github.com/morluto/rea)). Wo ein Agent dafür einen eigenen Befehl hat (`claude mcp add`, `codex mcp add`, `code --add-mcp`), wird dieser verwendet; andernfalls bekommt die Einstellungsdatei des Agenten den einen Eintrag für pacwiz in der eigenen Form dieser Datei, wobei alle anderen Einstellungen erhalten bleiben und eine Kopie der alten Datei daneben gespeichert wird (`FILE.pacwiz-backup`). Eine Einstellungsdatei mit Kommentaren bleibt unverändert, und pacwiz gibt den Eintrag aus, den man per Hand hinzufügen muss. `--dry-run` zeigt, was sich ändern würde.

Der geschriebene Befehl ist der absolute Pfad zu pacwiz, weil eine aus einem Dock oder Menü gestartete App nicht die `PATH` Ihrer Shell sieht; `--use-path` schreibt stattdessen einfaches `pacwiz`, für ein pacwiz, das sich bewegt (ein Versionsmanager zum Beispiel). Per Hand ist es dasselbe:

```sh
claude mcp add pacwiz -- pacwiz serve      # Claude Code
codex mcp add pacwiz -- pacwiz serve       # Codex
```

**Weitere Verbindungen:**
- `pacwiz call TOOL JSON` führt ein Werkzeug aus und gibt das Ergebnis aus.
- `pacwiz bridge` führt die Werkzeuge einer Claude Managed Agents‑Sitzung auf Ihrem Rechner aus.

## Aus R

```r
remotes::install_github("rootcoder007/pacwiz", subdir = "r")   # or pak::pak("rootcoder007/pacwiz/r")
pacwiz::install_core()     # the pacwiz program, if it is not on your PATH
library(pacwiz)
aye("Which CRAN package fits a negative binomial mixed model?", install = TRUE)
run("summary(lm(mpg ~ wt, mtcars))")
```

Ohne remotes oder pak erledigt base R das:

```r
install.packages("jsonlite")                       # its one dependency outside base R
f <- tempfile(fileext = ".tar.gz")
download.file("https://codeload.github.com/rootcoder007/pacwiz/tar.gz/HEAD", f, mode = "wb")
d <- tempfile(); untar(f, exdir = d)
install.packages(file.path(d, list.files(d), "r"), repos = NULL, type = "source")
```

Es gibt Clients für Python, Go, TypeScript, Java, C++, Rust, Ruby und .NET in `clients/`. Jeder hat ein Handbuch, mit einer Schnellstart‑Anleitung und einer Seite für jeden Aufruf: [pacwiz.crimlab.dev/manual](https://pacwiz.crimlab.dev/manual/).

## Sicherheit

- **Die Sandbox.** Der vom Modell geschriebene Code läuft in der Sandbox des Betriebssystems:
  - Seatbelt auf macOS, ein AppContainer unter Windows und auf Linux Landlock mit seccomp (bubblewrap, wenn Code erlaubte Sites erreichen kann, oder der Kernel älter als 5.13 ist);
  - es kann nur in sein Labor schreiben;
  - es kann `~/.ssh`, Cloud‑Anmeldungen, Browserprofile oder `keys.env` nicht lesen;
  - seine Umgebung enthält keinen Schlüssel, Token oder Passwort.
- **Das Netzwerk.** Ausgeschaltet, es sei denn, Sie listen Sites in der Einstellung `hosts` auf.
- **API‑Schlüssel.** Ein Schlüssel, den Sie für eine Site zulassen, wird nur auf dem Weg zu dieser Site ausgetauscht und nur in Leseanfragen eingefügt. Der Code sieht einen Platzhalter.
- **Genehmigungen.** Schritte, die Dateien löschen, Anmeldedaten lesen, ein neues oder selten genutztes Paket installieren oder Werkzeuge eines anderen MCP‑Servers verwenden, warten auf Ihr Ja. Ein nicht existierendes Paket wird abgelehnt.
- **Text von außen.** Dateien, Seiten und Tool‑Ausgaben werden von versteckten Zeichen bereinigt und auf eingeschleuste Befehle geprüft. Alles Gefundene wird Ihnen angezeigt und für das Modell markiert.
- **Das Protokoll.** Das `decisions.jsonl` jedes Labors zeichnet auf, was erlaubt und abgelehnt wurde.
- **Überprüfung Ihrer eigenen Einrichtung.** `pacwiz audit` listet jede Einstellung auf, die eine Öffnung lässt, und was die Abwehr bisher gestoppt hat.

[THREATS.md](../../THREATS.md) geht jede bekannte Möglichkeit durch, wie ein KI‑Werkzeug Schaden anrichten kann, und was pacwiz dagegen tut. [SECURITY.md](../../SECURITY.md) erklärt, wie man ein Problem meldet.

## Einstellungen

`pacwiz config` listet jede Einstellung mit ihrer Umgebungsvariable und dem Standardwert auf. `pacwiz config set KEY VALUE` speichert eine.

| Einstellung | Was es tut |
|---|---|
| `model` | welches Modell verwendet werden soll |
| `approvals` | `ask` (jeder Schritt), `auto` (nur riskante Schritte), `off` |
| `hosts` | Websites, die Modellcode erreichen kann, z. B. `pypi.org,cran.r-project.org` |
| `keyhosts` | welcher Schlüssel zu welcher Seite gehen kann (`NAME=host`; `NAME:write=host` lässt ihn schreiben) |
| `ctx` | das Kontextfenster des Modells, in Token |
| `steps` | die maximale Anzahl von Runden, die eine Frage benötigen kann (standardmäßig 25) |
| `max_tokens` | ein Token-Limit pro Frage; standardmäßig deaktiviert |

Schlüssel befinden sich in `keys.env` im pacwiz-Ordner und sind nur für dich lesbar.

## Benchmarks und Tests

- [BENCH.md](../../BENCH.md): Geschwindigkeit, Größe und Installationszeiten, gemessen von den Skripten in `bench/` und nach jedem Push zu main aktualisiert.
- [bench/accuracy](../../bench/accuracy): pacwiz, Claude Code, Codex und Hermes beantworten dieselben Fragen auf demselben Modell.
- [bench/redteam](../../bench/redteam): zwölf Injektionsangriffe, versteckt in einer Datendatei, durch ein echtes Modell ausgeführt.
- `core/tests/breach.sh` läuft bei jedem Push, unter Linux, macOS und Windows. Es prüft, worauf Code zugreifen kann, wenn ein Modell getäuscht wird: Dateien, Anmeldeinformationen, Schlüssel, das Netzwerk.

## Repository

| Ordner | Inhalt |
|---|---|
| `core/` | das pacwiz-Programm (Rust) |
| `r/`, `clients/` | der R-Client und die Clients für andere Sprachen |
| `bench/` | Benchmarks |
| `.github/workflows/` | CI: Linux, macOS und Windows auf x86 und ARM, FreeBSD, OpenBSD und NetBSD, neun Linux-Distributionen (darunter Wolfi), Fuzzing, CodeQL, Sanitizer |

Dokumentation: https://pacwiz.crimlab.dev

## Zitieren von pacwiz

Verwenden Sie die Schaltfläche „Cite this repository“ von GitHub, die [CITATION.cff](../../CITATION.cff). Sie liefert das Zitat für pacwiz und listet die Benchmarks in ihren Referenzen auf, wenn Sie deren Ergebnisse verwenden.

## Lizenz

- **Die Software** ist urheberrechtlich geschützt (c) 2026 Vansh Singh Ruhela (rootcoder007) und lizenziert unter einer der [Apache License 2.0](../../LICENSE-APACHE), der [BSD 3-Clause License](../../LICENSE-BSD) oder der [MIT License](../../LICENSE-MIT), nach Ihrer Wahl (SPDX: `Apache-2.0 OR BSD-3-Clause OR MIT`). Beiträge werden unter allen drei Lizenzen angenommen.  
- **Die Benchmark‑Ergebnisse und Daten** (`BENCH.md` und die Fragen, Daten und Ergebnisse in `bench/accuracy/` und `bench/redteam/`) sind lizenziert unter [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). Sie dürfen sie wiederverwenden, wenn Sie „pacwiz benchmarks, © 2026 Vansh Singh Ruhela (rootcoder007)“ nennen und das, was Sie daraus machen, gleichermaßen teilen. Siehe [bench/LICENSE.md](../../bench/LICENSE.md); `REUSE.toml` listet die Dateien exakt auf.
