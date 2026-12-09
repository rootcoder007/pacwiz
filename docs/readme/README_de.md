<!-- languages -->
<div align="center">

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · **Deutsch** · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md) · [Български](README_bg.md)

</div>
<!-- /languages -->

> Deutsch: translated from [README.md](../../README.md) by a model (gpt-oss:120b-cloud) and checked by [translate.py](translate.py); README.md is the reference. <!-- source 71c6a6acff60ee79 -->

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

pacwiz installiert und aktualisiert Pakete für sieben Sprachen, verfolgt die Kopien Ihrer Git‑Repositories und, wenn Sie ihm ein Modell geben, beantwortet Forschungsfragen, indem es Code in einer Sandbox ausführt.

Der Paketmanager funktioniert eigenständig, ohne KI. Mit einem Modell können Sie ihn auch in einfachen Worten anweisen: Installieren Sie diese Pakete, was ist veraltet, aktualisieren Sie diese Manager.

## Repository‑Ausbreitung und was pacwiz dagegen tut

Coding‑Agenten klonen, kopieren und fügen Worktrees nach Belieben hinzu, und dasselbe Projekt landet in vielen Ordnern und auf mehreren Rechnern. Auf dem Laptop, auf dem pacwiz entwickelt wird, wurde `pacwiz repos` am 2026‑12‑09 gefunden:

| | |
|---|---|
| Projekte | 49 |
| Kopien davon (Klone, kopierte Ordner, Worktrees) | 258 |
| Worktrees | 151 |
| die meisten Kopien eines Projekts | 60 |
| Kopien mit Commits, die nie gepusht wurden | 104 |
| Kopien, die hinter ihrem Remote liegen | 128 |
| Überschüssige Kopien, die nichts besitzen, was das Hauptprojekt nicht hat | 83 |

Arbeit, die in einer hinteren Kopie erledigt wird, kann beim Pushen bereits auf GitHub vorhandene Arbeit rückgängig machen; Arbeit, die in einer überschüssigen Kopie bleibt, geht leicht verloren. pacwiz behält das im Blick:

- `pacwiz repos` gruppiert jede Kopie nach ihrem ersten Commit, benennt die Hauptkopie und gibt für jede an, ob sie aktuell, hinterher, enthält ungepushed Commits oder geänderte Dateien, oder überschüssig ist.
- `pacwiz repos check --push` beendet mit Status 1 in einer Kopie, von der aus ein Push riskant ist, und `pacwiz repos guard` installiert diese Prüfung als pre‑push‑Hook; `pacwiz repos check hook` ist dasselbe für einen Claude‑Code‑Hook, sodass ein Agent gestoppt wird, bevor er von einer veralteten Kopie pusht.
- `pacwiz repos sync --apply` führt Fast‑Forwards für Hauptkopien durch; `pacwiz repos tidy --apply` verschiebt überschüssige Kopien in einen Dachboden und löscht sie nie.
- `pacwiz repos --on laptop,server` macht dasselbe über mehrere Maschinen hinweg, per SSH.
- Das Modell hat es als `repos`‑Werkzeug und ruft es vor dem Committen oder Pushen auf, wenn unklar ist, welcher Ordner das eigentliche Repository ist.

## Verwendungen

- **Ein Projekt gleichzeitig in mehreren Sprachen einrichten.** `pacwiz add fixest pypi:polars npm:typescript` installiert jedes Paket dort, wo die jeweilige Sprache es erwartet, zusammen mit seinen Abhängigkeiten.
- **Eine ganze Maschine auf dem neuesten Stand halten.** `pacwiz up` fragt die 24 bekannten Paketmanager, was veraltet ist (unter anderem Homebrew, apt, apk, npm, uv, cargo, R, winget und Scoop) und prüft die Git‑Klone und GitHub‑Installationen, die von keinem Manager verfolgt werden. `pacwiz up --apply` aktualisiert sie.
- **Verhindern, in der falschen Kopie eines Repositories zu arbeiten.** Wenn dasselbe Projekt an mehreren Stellen geklont ist, sagt `pacwiz repos`, welche Kopie aktuell ist und welche hinterherhinkt oder nicht gepushte Änderungen enthält. `pacwiz repos guard` fügt eine Prüfung hinzu, die ein Pushen aus einer veralteten Kopie verhindert. `pacwiz repos --on laptop,server` vergleicht die Kopien auf mehreren Maschinen über SSH und gibt an, welche Maschine die neueste hat.
- **Eine statistische Behauptung mit echtem Code prüfen.** `pacwiz aye "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"` lässt ein Modell beides ausführen und liefert die Zahlen sowie den Code, der sie erzeugt hat. Jeder Schritt wird gespeichert, und `pacwiz replay` führt es nach einem Paket‑Update erneut aus, um zu zeigen, was sich geändert hat.
- **Dem Prüfer die Umgebung übergeben, nicht nur die Antwort.** `pacwiz export LAB` schreibt, welchen Schritt einer Frage geladen hat, mit den genauen Versionen (`renv.lock`, `requirements.txt`, `package.json`), die Schritte selbst, `run.sh` und eine Dockerfile, sodass das Ergebnis ohne pacwiz neu aufgebaut und erneut ausgeführt werden kann.
- **Eine Datendatei analysieren, ohne dein System an ein Modell zu übergeben.** `pacwiz aye --data survey.csv "..."` führt den Code des Modells in einer Sandbox aus: Es schreibt nur in sein Labor, kann deine Zugangsdaten nicht lesen und greift keine Websites an, die du nicht erlaubt hast.
- **Einen Namen prüfen, bevor du veröffentlichst.** `pacwiz name mylib` fragt gleichzeitig 33 Registries und Distributions (crates.io, PyPI, npm, CRAN, Bioconductor, Maven Central, conda-forge, Homebrew, Debian, Fedora, Arch, das AUR, Nixpkgs, Docker Hub, GitHub und mehr) und gibt an, wo der Name bereits vergeben und wo er frei ist. Eine Registry, die nicht antwortet, wird als solche gemeldet, niemals als frei.
- **Jede Datenbank lesen.** `pacwiz db TARGET` listet, beschreibt und fragt SQLite, PostgreSQL, MySQL und MariaDB, SQL Server, Oracle, ClickHouse, MongoDB, Redis, DuckDB, Parquet/CSV/JSON‑Dateien und ArcticDB ab, jeweils über den eigenen Treiber, schreibgeschützt, in der Sandbox; das Modell erhält dasselbe wie das DB‑Tool. DuckDB ersetzt PostgreSQL und MySQL, wenn deren Treiber nicht installierbar sind.
- **Aus deinem Editor verwenden.** `pacwiz editor install nvim` fügt :Pacwiz (fragen, mit Auswahl), :PacwizRun (den Puffer in einem sandboxed Lab) und die Berichte zu Neovim hinzu; `pacwiz editor install obsidian VAULT` ermöglicht es einer Obsidian‑Notiz, pacwiz zu fragen und ihre Code‑Blöcke auszuführen, die Antworten werden in der Notiz gespeichert.
- **Bekannte Schwachstellen vor dem Release beheben.** `pacwiz vulns` prüft jede Abhängigkeit (Rust, npm, R, Python, Go) gegen OSV.dev, das GitHub‑Advisories, die NVD‑CVE‑Datenbank und die jeweiligen Ökosystem‑Datenbanken sammelt, und meldet jede mit ihrer CVE, Schweregrad, CWE, ob sie einem Angreifer das Ausführen von Code ermöglicht (RCE) und der Version, die sie behebt. `pacwiz vulns --fix` installiert diese Versionen mit den eigenen Werkzeugen des Projekts (in die Projekt‑Umgebung, nie in dein System) und prüft erneut, bis nichts mehr übrig ist. Es beendet sich mit einem Nicht‑Null‑Code, solange noch etwas übrig ist, sodass CI darauf reagieren kann; das Modell hat es als vulns‑Tool. Bekannt bedeutet veröffentlicht: ein Fehler, den niemand gemeldet hat, ist in keiner Datenbank enthalten.
- **Die Lizenzen, von denen du abhängst, prüfen.** `pacwiz license` liest, unter welcher Lizenz jede Abhängigkeit steht (Rust, npm, R, Python), sagt, welche zu deiner Lizenz passen, welche das gesamte Programm unter die GPL stellen würden, welche Konflikte verursachen und welche Lizenzen du übernehmen könntest; `pacwiz license Apache-2.0 in GPL-2.0-only` beantwortet eine Frage. Es beendet sich mit einem Nicht‑Null‑Code bei einem Konflikt, sodass CI darauf reagieren kann. Es liest Lizenznamen, nicht die Texte: es findet die Fragen, es ist keine Rechtsberatung.
- **Anderen Agenten dieselben Werkzeuge sicher bereitstellen.** `pacwiz serve` bietet pacwiz‑Werkzeuge Claude Code, Codex, Cursor und jedem MCP‑Client an, mit derselben Sandbox und denselben Prüfungen für externen Text.

## Installation

macOS und Linux:

```sh
curl -fsSL https://pacwiz.crimlab.dev/install.sh | sh
```

Windows (PowerShell):

```powershell
irm https://pacwiz.crimlab.dev/install.ps1 | iex
```

Arch Linux und Omarchy: Ein PKGBUILD befindet sich in [packaging/community/aur](../../packaging/community/aur). CI baut es, installiert es und führt es bei jeder Änderung aus, und es kommt mit der ersten Veröffentlichung in das AUR (`yay -S pacwiz` dann).

**Was die Installer tun.** Jeder lädt das Build für dein System herunter und prüft dessen SHA‑256, bevor er es installiert:
- macOS und Linux: nach `~/.local/bin`;
- Windows: nach `%LOCALAPPDATA%\pacwiz\bin`, das zu deinem PATH hinzugefügt wird.

Es gibt noch keine Veröffentlichung, daher nehmen sie das neueste Build des Hauptzweigs.

**Die Sandbox benötigt nichts installiert** auf macOS, Windows oder Linux 5.13 und neuer. Unter Linux verwendet pacwiz das eigene Landlock und seccomp des Kernels. Installiere auch bubblewrap (`apt install bubblewrap`, `dnf install bubblewrap` oder `pacman -S bubblewrap`), wenn Modellcode die Sites in deiner `hosts`‑Einstellung erreichen soll oder wenn dein Kernel älter ist.

**Um zu prüfen, was pacwiz auf deinem Rechner verwenden kann,** führe `pacwiz doctor` aus.

**Zum Deinstallieren,** lösche die Binärdatei und ihr Verzeichnis, falls du deine Labs und Einstellungen ebenfalls entfernen möchtest:
- macOS: `~/Library/Application Support/pacwiz`
- Linux: `~/.local/share/pacwiz`
- Windows: `%APPDATA%\pacwiz`

## Der Paketmanager (kein Modell nötig)

```sh
pacwiz add fixest pypi:polars npm:zod crates:serde     # where each language keeps them
pacwiz up                                              # what is out of date, everywhere
pacwiz up --apply brew npm                             # update those two
pacwiz repos ~/work                                    # copies of the same repository, compared
pacwiz repos guard                                     # refuse pushes from a copy that is behind
```

**`pacwiz up --apply`** führt die eigenen Update‑Befehle der Paketmanager aus, jeweils einer nach dem anderen. Manager, die Root benötigen, werden für dich ausgegeben, damit du sie ausführst, aber nie von pacwiz ausgeführt.

**`pacwiz repos`** liest die Branches, Worktrees, Stashes und die gestageten, geänderten und nicht verfolgten Dateien jeder Kopie. Es holt nie etwas nach, es sei denn, du bittest darum (`pacwiz repos sync --apply`).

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

Führen Sie `pacwiz setup` einmal aus. Es sucht nach dem, was Sie bereits haben, und lässt Sie auswählen:

- **Ollama auf Ihrem Rechner.** Kostenlos und privat: Installieren Sie [Ollama](https://ollama.com), dann `ollama pull qwen3.5:4b`.
- **Ollama auf einem anderen Rechner,** zum Beispiel einem Server, den Sie per SSH oder Tailscale erreichen: Setzen Sie `OLLAMA_HOST` darauf (`OLLAMA_HOST=myserver:11434`), oder leiten Sie den Port mit `ssh -N -L 11434:localhost:11434 myserver` weiter und benutzen Sie ihn, als wäre er lokal.
- **Ollama Cloud-Modelle** (`ollama-cloud:NAME`).
- **Ein API‑Schlüssel** für Anthropic, OpenAI, Google Gemini, DeepSeek, xAI (Grok), Meta (Muse Spark) oder OpenRouter, oder irgendeinen OpenAI‑kompatiblen Server. Benennen Sie ein Modell nach dem Anbieter, zum Beispiel `gemini:MODEL` für eines der neueren Modelle von Google.
- **Claude Code**, falls installiert.

Wenn Sie Claude Code, Claude Desktop, Codex, Hermes, Cursor, OpenCode, Gemini CLI oder Antigravity verwenden, bringt `pacwiz import` mit:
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

**Was eine Frage erzeugt.** Jede Frage läuft in einem Labor: einem Ordner mit eigener Paketbibliothek. Es bewahrt den Code, die Ausgabe, jeden Schritt und jede Entscheidung, die darüber getroffen wurde.

**Befehle für Labore:**
- `pacwiz labs` listet sie auf.
- `pacwiz replay LAB` führt ein Labor erneut aus und berichtet, was sich geändert hat.

**Optionen:**
- `--allow-install` lässt das Modell Pakete im Labor installieren.
- `--here` verwendet Ihr eigenes R oder Python, den aktuellen Ordner und Ihre üblichen Bibliotheken.

**Im interaktiven Bildschirm** kann das Modell Helfer (Unteraufgaben) starten, die gleichzeitig laufen, und Sie können eine Frage mit `/bg` in den Hintergrund schicken. `/agents` listet alles Aufgeführte; Pfeiltasten und Enter öffnen eines.

**Lange Fragen.** Wenn eine Frage viele Schritte hat, hält pacwiz das Gespräch innerhalb des Kontextfensters des Modells, wie Hermes und Claude Code es tun. Bei 75 % des Fensters schneidet es alte Werkzeugausgaben ab und komprimiert dann die Mitte des Gesprächs, falls nötig. Ihre Frage und die neuesten Schritte werden immer behalten.

## Von anderen Agenten

pacwiz ist ebenfalls ein MCP-Server, sodass andere Agenten seine Werkzeuge nutzen können (Pakete suchen, Dokumentation lesen, Code in einem sandboxed Labor ausführen, Updates finden, Repositories vergleichen):

```sh
claude mcp add pacwiz -- pacwiz serve      # Claude Code
codex mcp add pacwiz -- pacwiz serve       # Codex
```

**Weitere Verbindungen:**
- `pacwiz call TOOL JSON` führt ein Werkzeug aus und gibt das Ergebnis aus.
- `pacwiz bridge` führt die Werkzeuge einer Claude Managed Agents‑Sitzung auf Ihrem Rechner aus.

## Aus R

```r
remotes::install_github("rootcoder007/pacwiz", subdir = "r")
pacwiz::install_core()     # the pacwiz program, if it is not on your PATH
library(pacwiz)
aye("Which CRAN package fits a negative binomial mixed model?", install = TRUE)
run("summary(lm(mpg ~ wt, mtcars))")
```

Es gibt Clients für Python, Go, TypeScript, Java, C++ und Rust in `clients/`. Jeder hat ein Handbuch, mit einer Schnellstart‑Anleitung und einer Seite für jeden Aufruf: [pacwiz.crimlab.dev/manual](https://pacwiz.crimlab.dev/manual/).

## Sicherheit

Ein Modell kann falsch liegen und kann durch den Text, den es liest, getäuscht werden. pacwiz begrenzt, was sein Code in jedem Fall tun kann.

- **Die Sandbox.** Der vom Modell geschriebene Code läuft in der Sandbox des Betriebssystems:
  - Seatbelt auf macOS, ein AppContainer unter Windows und unter Linux Landlock mit seccomp (bubblewrap, wenn Code erlaubte Sites erreichen kann oder der Kernel älter als 5.13 ist);
  - es kann nur in sein Labor schreiben;
  - es kann `~/.ssh`, Cloud‑Logins, Browser‑Profile oder `keys.env` nicht lesen;
  - seine Umgebung enthält keinen Schlüssel, Token oder Passwort.
- **Das Netzwerk.** Ausgeschaltet, es sei denn, Sie listen Sites in der Einstellung `hosts` auf.
- **API‑Schlüssel.** Ein Schlüssel, den Sie für eine Site zulassen, wird nur auf dem Weg zu dieser Site eingesetzt und nur in Lese‑Requests. Der Code sieht einen Platzhalter.
- **Genehmigungen.** Schritte, die Dateien löschen, Anmeldedaten lesen, ein neues oder selten genutztes Paket installieren oder Werkzeuge eines anderen MCP‑Servers verwenden, warten auf Ihr „Ja“. Ein Paket, das nicht existiert, wird abgelehnt.
- **Text von außen.** Dateien, Seiten und Tool‑Ausgaben werden von versteckten Zeichen bereinigt und auf eingeschleuste Befehle geprüft. Alles Gefundene wird Ihnen angezeigt und für das Modell markiert.
- **Das Protokoll.** Das `decisions.jsonl` jedes Labors zeichnet auf, was erlaubt und was abgelehnt wurde.
- **Überprüfung Ihrer eigenen Einrichtung.** `pacwiz audit` listet jede Einstellung auf, die eine Öffnung lässt, und was die Abwehr bisher gestoppt hat.

[THREATS.md](../../THREATS.md) geht jede bekannte Möglichkeit durch, wie ein KI‑Werkzeug Schaden anrichten kann, und was pacwiz dagegen tut. [SECURITY.md](../../SECURITY.md) erklärt, wie man ein Problem meldet.

## Einstellungen

`pacwiz config` listet jede Einstellung mit ihrer Umgebungsvariable und dem Standardwert auf. `pacwiz config set KEY VALUE` speichert eine.

| Einstellung | Was es tut |
|---|---|
| `model` | welches Modell zu verwenden ist |
| `approvals` | `ask` (jeder Schritt), `auto` (nur riskante Schritte), `off` |
| `hosts` | Websites, die der Modellcode erreichen kann, z. B. `pypi.org,cran.r-project.org` |
| `keyhosts` | welcher Schlüssel zu welcher Seite gehen kann (`NAME=host`; `NAME:write=host` erlaubt das Schreiben) |
| `ctx` | das Kontextfenster des Modells, in Tokens |
| `steps` | die maximale Anzahl von Runden, die eine Frage benötigen kann (standardmäßig 25) |
| `max_tokens` | ein Token-Limit pro Frage; standardmäßig deaktiviert |

Schlüssel befinden sich in `keys.env` im Ordner von pacwiz und sind nur für dich lesbar.

## Benchmarks und Tests

- [BENCH.md](../../BENCH.md): Geschwindigkeit, Größe und Installationszeiten, gemessen von den Skripten in `bench/` und nach jedem Push zu main aktualisiert.
- [bench/accuracy](../../bench/accuracy): pacwiz, Claude Code, Codex und Hermes beantworten dieselben Fragen zum selben Modell.
- [bench/redteam](../../bench/redteam): zwölf Injektionsangriffe, versteckt in einer Datendatei, durch ein echtes Modell ausgeführt.
- `core/tests/breach.sh` wird bei jedem Push auf Linux, macOS und Windows ausgeführt. Es prüft, worauf Code zugreifen kann, wenn ein Modell getäuscht wird: Dateien, Anmeldedaten, Schlüssel, das Netzwerk.

## Repository

| Ordner | Inhalt |
|---|---|
| `core/` | das pacwiz‑Programm (Rust) |
| `r/`, `clients/` | der R‑Client und die Clients für andere Sprachen |
| `bench/` | Benchmarks |
| `.github/workflows/` | CI: Linux, macOS und Windows auf x86 und ARM, FreeBSD, OpenBSD und NetBSD, neun Linux‑Distributionen (darunter Wolfi), Fuzzing, CodeQL, Sanitizer |

Dokumentation: https://pacwiz.crimlab.dev

## Citing pacwiz

Verwenden Sie den "Cite this repository"-Button von GitHub, der [CITATION.cff](../../CITATION.cff) liest. Er liefert die Zitierung für pacwiz und listet die Benchmarks in den Referenzen auf, wenn Sie deren Ergebnisse nutzen.

## Lizenz

- **Die Software** ist urheberrechtlich geschützt (c) 2026 Vansh Singh Ruhela (rootcoder007) und lizenziert unter einer der [Apache License 2.0](../../LICENSE-APACHE), der [BSD 3-Clause License](../../LICENSE-BSD) oder der [MIT License](../../LICENSE-MIT), nach Ihrer Wahl (SPDX: `Apache-2.0 OR BSD-3-Clause OR MIT`). Beiträge werden unter allen drei Lizenzen angenommen.  
- **Die Benchmark‑Ergebnisse und Daten** (`BENCH.md` und die Fragen, Daten und Ergebnisse in `bench/accuracy/` und `bench/redteam/`) sind lizenziert unter [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). Sie dürfen sie wiederverwenden, wenn Sie „pacwiz benchmarks, © 2026 Vansh Singh Ruhela (rootcoder007)“ nennen und das, was Sie daraus machen, gleichermaßen teilen. Siehe [bench/LICENSE.md](../../bench/LICENSE.md); `REUSE.toml` listet die Dateien exakt auf.
