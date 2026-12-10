<!-- languages -->
<div align="center">

<sub>[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · **Italiano** · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md) · [Български](README_bg.md)</sub>

</div>
<!-- /languages -->

> Italiano: translated from [README.md](../../README.md) by a model (gpt-oss:120b-cloud) and checked by [translate.py](translate.py); README.md is the reference. <!-- source 0c50c7e5736aa0c9 -->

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
[![Rust 1.89+](https://img.shields.io/badge/rust-1.89%2B-b7410e)](../../core/Cargo.toml)
[![Docs](https://img.shields.io/badge/docs-pacwiz.crimlab.dev-d7261e)](https://pacwiz.crimlab.dev)
[![Licence: Apache-2.0 OR BSD-3-Clause OR MIT](https://img.shields.io/badge/licence-Apache--2.0%20OR%20BSD--3--Clause%20OR%20MIT-brightgreen)](../../README.md#licence)
[![OpenSSF Best Practices](https://www.bestpractices.dev/projects/17879/badge)](https://www.bestpractices.dev/projects/17879)
[![Benchmarks: CC BY-SA 4.0](https://img.shields.io/badge/benchmarks-CC%20BY--SA%204.0-555)](../../bench/LICENSE.md)

</div>

pacwiz installa e aggiorna pacchetti per sette linguaggi, tiene traccia delle copie dei tuoi repository git e, se gli fornisci un modello, risponde a domande di ricerca eseguendo codice in un sandbox.

Il gestore di pacchetti funziona da solo, senza IA. Con un modello, puoi anche chiedergli in parole semplici: installa questi pacchetti, cosa è obsoleto, aggiorna questi gestori.

## Espansione del repository, e cosa fa pacwiz al riguardo

Gli agenti di codifica clonano, copiano e aggiungono worktree liberamente, e lo stesso progetto finisce in molte cartelle e su diversi macchine. Sulla macchina su cui pacwiz è sviluppato, `pacwiz repos` trovato, il 2026-12-09:

| | |
|---|---|
| progetti | 49 |
| copie di essi (cloni, cartelle copiate, worktree) | 258 |
| worktree | 151 |
| il maggior numero di copie di un progetto | 60 |
| copie che contengono commit mai pushati | 104 |
| copie in ritardo rispetto al loro remote | 128 |
| copie di riserva, senza nulla che manchi a quella principale | 83 |

Il lavoro effettuato in una copia in ritardo può annullare, al push, il lavoro già presente su GitHub; il lavoro lasciato in una copia di riserva è facile da perdere. pacwiz tiene sotto controllo questo:

- `pacwiz repos` raggruppa ogni copia per il suo primo commit, assegna un nome a quella principale e indica per ciascuna se è corrente, in ritardo, contiene commit non pushati o file modificati, o è di riserva.
- `pacwiz repos check --push` restituisce 1 in una copia da cui è rischioso pushare, e `pacwiz repos guard` installa quel controllo come hook pre‑push; `pacwiz repos check hook` è lo stesso per un hook Claude Code, così un agente viene fermato prima di pushare da una copia obsoleta.
- `pacwiz repos sync --apply` avanza rapidamente le copie principali; `pacwiz repos tidy --apply` sposta le copie di riserva in una soffitta e non le elimina mai.
- `pacwiz repos --on machine1,machine2` fa lo stesso tra macchine, via ssh.
- Il modello lo ha come strumento `repos`, e lo invoca prima di fare commit o push quando non è sicuro quale cartella sia il vero repository.

## Utilizzi

- **Configura un progetto in più linguaggi contemporaneamente.** `pacwiz add fixest pypi:polars npm:typescript` installa ogni pacchetto dove il proprio linguaggio lo prevede, con le relative dipendenze. Un pacchetto già presente ma più vecchio della sua ultima versione (CRAN, r-universe, GitHub, PyPI, npm, crates.io, Go, RubyGems) viene aggiornato, e pacwiz lo segnala, invece di mantenere la copia vecchia perché qualcosa è installato. Le loro dipendenze che hanno una versione più recente (R e Python) sono elencate e offerte anche; `pacwiz add --deps` le aggiorna senza chiedere.  
- **Mantieni aggiornato un intero computer.** `pacwiz up` chiede ai 24 gestori di pacchetti che conosce cosa è obsoleto (Homebrew, apt, apk, npm, uv, cargo, R, winget e Scoop tra gli altri) e controlla i clone git e le installazioni GitHub che nessun gestore traccia. `pacwiz up --apply` le aggiorna.  
- **Smetti di lavorare nella copia sbagliata di un repository.** Con lo stesso progetto clonato in più posti, `pacwiz repos` indica quale copia è corrente e quali sono in ritardo o contengono lavoro non pushato. `pacwiz repos guard` aggiunge un controllo che impedisce un push da una copia obsoleta. `pacwiz repos --on machine1,machine2` confronta le copie su più macchine via ssh e indica quale macchina ha la più recente.  
- **Verifica un'affermazione statistica con codice reale.** `pacwiz aye "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"` ha un modello che esegue entrambi e risponde con i numeri e il codice che li ha prodotti. Ogni passaggio è conservato, e `pacwiz replay` lo esegue di nuovo dopo un aggiornamento del pacchetto per mostrare cosa è cambiato.  
- **Fornisci al revisore l'ambiente, non solo la risposta.** `pacwiz export LAB` scrive cosa ha caricato ogni passaggio di una domanda, alle versioni esatte (`renv.lock`, `requirements.txt`, `package.json`), i passaggi stessi, `run.sh` e un Dockerfile, così il risultato può essere ricostruito e rieseguito senza pacwiz.  
- **Analizza un file di dati senza consegnare la tua macchina a un modello.** `pacwiz aye --data survey.csv "..."` esegue il codice del modello in una sandbox: scrive solo nel suo laboratorio, non può leggere le tue credenziali e non accede a nessun sito web che non hai autorizzato.  
- **Verifica un nome prima di pubblicarlo.** `pacwiz name mylib` interroga 33 registri e distribuzioni contemporaneamente (crates.io, PyPI, npm, CRAN, Bioconductor, Maven Central, conda-forge, Homebrew, Debian, Fedora, Arch, l'AUR, Nixpkgs, Docker Hub, GitHub e altri) e indica dove il nome è già preso e dove è libero. Un registro che non risponde è segnalato come tale, mai come libero.  
- **Leggi qualsiasi database.** `pacwiz db TARGET` elenca, descrive e interroga SQLite, PostgreSQL, MySQL e MariaDB, SQL Server, Oracle, ClickHouse, MongoDB, Redis, DuckDB, file Parquet/CSV/JSON e ArcticDB, ciascuno tramite il proprio driver, in sola lettura, nella sandbox; il modello ottiene lo stesso risultato dello strumento db. DuckDB sostituisce PostgreSQL e MySQL dove il loro driver non può essere installato.  
- **Usalo dal tuo editor.** `pacwiz editor install nvim` aggiunge :Pacwiz (chiedi, con la selezione), :PacwizRun (il buffer in un laboratorio sandbox) e i report a Neovim; `pacwiz editor install obsidian VAULT` permette a una nota Obsidian di chiedere a pacwiz e di eseguire i suoi blocchi di codice, le risposte vengono conservate nella nota.  
- **Correggi le vulnerabilità note prima di distribuire.** `pacwiz vulns` controlla ogni dipendenza (Rust, npm, R, Python, Ruby, .NET, Go) contro OSV.dev: cosa fissano i lockfile, nella cartella e in ogni sottocartella (Cargo.lock, package-lock.json, file requirements, Gemfile.lock, packages.lock.json, go.sum, renv.lock), mai quello che questa macchina ha installato. OSV.dev raccoglie gli avvisi di GitHub, i CVE del NVD e il database di ciascun ecosistema; ogni risultato include il suo CVE, gravità, CWE, se permette a un attaccante di eseguire codice (RCE) e la versione che lo risolve. `pacwiz vulns --fix` installa quelle versioni con gli strumenti del progetto (nell'ambiente del progetto, mai nel tuo sistema) e ricontrolla finché non rimane nulla. Esce con codice diverso da zero finché ne resta una, così la CI può bloccarlo; il modello lo ha come strumento vulns. `pacwiz vulns --code` legge invece il tuo codice, con le regole di sicurezza di Semgrep per nove linguaggi e le regole di pacwiz per codice R, Python e Go che avvolge una libreria crittografica C (lunghezze di chiave e buffer non verificate, il difetto trovato in rmorie); Semgrep legge il codice e non lo esegue, e pacwiz lo installa nella sua cartella da una lista hash‑locked. Conosciuto significa pubblicato: un difetto non segnalato da nessuno non è presente in alcun database.  
- **Revisiona un pacchetto R come fanno i revisori di rOpenSci e CRAN.** `pacwiz review` esegue goodpractice (R CMD check, copertura dei test riga per riga, complessità, linters di lintr, ortografia e i suoi consigli) e, per un pacchetto conforme agli standard software statistici di rOpenSci (`@srrstats` tag), il controllo srr che ogni standard sia affrontato. Gli strumenti e le dipendenze del pacchetto vanno nella libreria propria di pacwiz, versioni correnti, mai nella tua. Esce con codice diverso da zero finché qualcosa deve essere corretto, così la CI può bloccarlo. I test e gli esempi del pacchetto stesso vengono eseguiti, come fai tu: è per i tuoi pacchetti, quindi non è uno strumento che il modello può chiamare.  
- **Verifica le licenze da cui dipendi.** `pacwiz license` legge sotto quale licenza è ogni dipendenza (Rust, npm, R, Python), indica quali sono compatibili con la tua licenza, quali porterebbero l'intero programma sotto GPL, quali sono in conflitto e quali licenze potresti adottare; `pacwiz license Apache-2.0 in GPL-2.0-only` risponde a una domanda. Esce con codice diverso da zero in caso di conflitto, così la CI può bloccarlo. Legge i nomi delle licenze, non i testi: individua le domande, non è consulenza legale.  
- **Fornisci ad altri agenti gli stessi strumenti, in modo sicuro.** `pacwiz serve` offre gli strumenti di pacwiz a Claude Code, Codex, Cursor e a qualsiasi client MCP, con la stessa sandbox e gli stessi controlli sul testo esterno. Inversamente, `pacwiz mcp add rea` fornisce al modello di pacwiz gli strumenti di reverse‑engineering di [REA](https://github.com/morluto/rea), e `pacwiz mcp add sculta` [Sculta](https://github.com/wrong-nebula/sculta) per la modellazione 3D; qualsiasi server MCP può essere aggiunto allo stesso modo.

## Requisiti

| | |
|---|---|
| **Sistemi** | Linux (x86_64, aarch64; glibc o musl), macOS (Apple silicon, Intel), Windows (x86_64, arm64): pronti compilati. FreeBSD, OpenBSD e NetBSD: compilati da sorgente dall'installatore (CI costruisce e testa tutti e tre). |
| **Sandbox** | Niente da installare su macOS (Seatbelt), Windows (AppContainer) o Linux 6.2 e successive (Landlock e seccomp). Su Linux, pacwiz usa bubblewrap quando è installato, e ne ha bisogno per far sì che il codice modello raggiunga i siti nella tua `hosts` impostazione o su un kernel più vecchio. Senza una sandbox funzionante, il codice modello non viene eseguito (`PACWIZ_SANDBOX=off` lo esegue senza una). Su Windows, raggiungere i siti consentiti richiede un'esenzione di loopback una tantum, che necessita di un amministratore. `pacwiz sandbox install` sceglie invece una sandbox Windows più forte, quella di Claude Code: chiede i diritti di amministratore una volta, vedi [the sandbox](../../README.md#the-sandbox-on-windows). |
| **Un modello** (solo per domande) | Ollama, sulla tua macchina o su un'altra; oppure una chiave API per Anthropic, OpenAI, Google Gemini, DeepSeek, xAI Grok, Meta Muse, Amazon Bedrock (Ergo a peso aperto di Amazon) o OpenRouter; oppure Claude Code. Il gestore di pacchetti, `repos`, `name`, `license`, `vulns` e `db` non ne hanno bisogno. |
| **Linguaggi** (solo quelli che usi) | R 4.1+; Python 3.9+ (uv rende le installazioni più veloci); Node.js 22.6+ (TypeScript gira nativamente da 22.6); Go; Rust; Java (un JDK, per l'agente proxy); Ruby. `git` per `pacwiz repos`, `ssh` per `--on`. |
| **Client** | R 4.1+, Python 3.9+, Node.js 22.6+, Go 1.26+, Java 11+, C++17, Rust 1.80+, Ruby 3.1+, .NET 8+, ciascuno con il programma pacwiz su `PATH`. |
| **Compilazione da sorgente** | Rust 1.89+ (`cargo`), e `git` o uno strumento di download. |

`pacwiz doctor` indica cosa ha trovato sulla tua macchina.

## Installazione

macOS e Linux:

```sh
curl -fsSL https://pacwiz.crimlab.dev/install.sh | sh
```

Nessun curl? Lo stesso con wget (anche quello di busybox funziona), e l'installatore poi scarica con wget:

```sh
wget -qO- https://pacwiz.crimlab.dev/install.sh | sh
```

Windows (PowerShell):

```powershell
irm https://pacwiz.crimlab.dev/install.ps1 | iex
```

Da `cmd`, o dove gli script potrebbero non essere eseguiti da una pipe (`curl.exe` è incluso in Windows 10 e versioni successive):

```bat
curl.exe -fsSLo install.ps1 https://pacwiz.crimlab.dev/install.ps1
powershell -ExecutionPolicy Bypass -File install.ps1
```

**Manualmente, senza alcuno strumento di download:** prendi il file per il tuo sistema dal [newest build](https://github.com/rootcoder007/pacwiz/releases/tag/dev) in a browser (`pacwiz-linux-x86_64`, `pacwiz-macos-aarch64`, `pacwiz-windows-x86_64.exe` e così via), con il suo `.sha256`, verificalo (`sha256sum pacwiz-linux-x86_64`, `shasum -a 256` su macOS, `Get-FileHash` su Windows), rendilo eseguibile (`chmod +x`) e posizionalo nella tua `PATH` come `pacwiz`. Ogni file ha anche un bundle Sigstore (`.sigstore.json`) per `cosign verify-blob`.

**Dal sorgente** (Rust 1.89+): `cargo install --locked --git https://github.com/rootcoder007/pacwiz pacwiz`.

Arch Linux e Omarchy: un PKGBUILD si trova in [packaging/community/aur](../../packaging/community/aur). La CI lo compila, lo installa e lo esegue ad ogni modifica.

**Cosa fanno gli installer.** Ognuno scarica il build per il tuo sistema e controlla il suo SHA-256 prima di installarlo, e anche la firma Sigstore quando [cosign](https://docs.sigstore.dev/cosign/system_config/installation/) è installato (`PACWIZ_REQUIRE_SIGNATURE=1` rende la firma obbligatoria):
- macOS e Linux: in `~/.local/bin`;
- Windows: in `%LOCALAPPDATA%\pacwiz\bin`, che aggiunge al tuo PATH.

Non c'è ancora una release, quindi usano il build più recente del branch principale.

**Il sandbox non richiede nulla di installato** su macOS, Windows o Linux 6.2 e versioni successive, dove pacwiz utilizza Landlock e seccomp del kernel. Installa anche bubblewrap (`apt install bubblewrap`, `dnf install bubblewrap` o `pacman -S bubblewrap`): pacwiz lo preferisce su Linux, permette al codice modello di raggiungere i siti nella tua `hosts` impostazione, ed è necessario su un kernel più vecchio. Senza un sandbox funzionante, il codice modello non viene eseguito.

**Per verificare cosa può usare pacwiz sulla tua macchina,** esegui `pacwiz doctor`.

**Per disinstallare,** elimina il binario e la sua cartella se vuoi rimuovere anche i tuoi laboratori e impostazioni:
- macOS: `~/Library/Application Support/pacwiz`
- Linux: `~/.local/share/pacwiz`
- Windows: `%APPDATA%\pacwiz`

## Dopo la prima release

Niente è ancora pubblicato. Ogni release sarà disponibile su questi canali, dai flussi di lavoro di rilascio in questo repository (`release.yml`, `publish.yml`, che eseguono una dry‑run su ogni canale prima di allora):

| dove | cosa | come installerai |
|---|---|---|
| GitHub Releases | il programma per ogni sistema, con SHA-256, firme Sigstore, SBOM e provenienza SLSA | gli installer sopra |
| Homebrew | il programma (tap `rootcoder007/pacwiz`) | `brew install rootcoder007/pacwiz/pacwiz` |
| crates.io | il programma e il client Rust | `cargo install pacwiz`; `cargo add pacwiz-client` |
| PyPI | il client Python | `pip install pacwiz` |
| npm | il client TypeScript | `npm install pacwiz` |
| Go | il client Go (tag `clients/go/vX.Y.Z`) | `go get github.com/rootcoder007/pacwiz/clients/go` |
| Maven Central | il client Java | `io.github.rootcoder007:pacwiz` |
| RubyGems | il client Ruby | `gem install pacwiz` |
| NuGet | il client .NET | `dotnet add package Pacwiz` |
| r-universe, then CRAN | il client R | `install.packages("pacwiz", repos = "https://rootcoder007.r-universe.dev")` |
| GitHub Container Registry | un’immagine Wolfi | `docker run --rm ghcr.io/rootcoder007/pacwiz` |
| AUR | Arch Linux, Omarchy | `yay -S pacwiz` |
| COPR | Fedora, EPEL | `sudo dnf copr enable rootcoder007/pacwiz && sudo dnf install pacwiz` |
| openSUSE Build Service | openSUSE, Debian, Ubuntu | il repository su build.opensuse.org |
| Scoop, winget | Windows (i manifest sono creati da `publish.yml` e inviati al rilascio) | `scoop install pacwiz`; `winget install pacwiz` |
| T2 SDE | T2 Linux (il pacchetto è in preparazione, come quello di noqtis, per i mirror T2 su crimlab.dev e noqtis.dev) | `t2 install pacwiz` |

## Il gestore di pacchetti (nessun modello necessario)

```sh
pacwiz add fixest pypi:polars npm:zod crates:serde     # where each language keeps them
pacwiz up                                              # what is out of date, everywhere
pacwiz up --apply brew npm                             # update those two
pacwiz repos ~/work                                    # copies of the same repository, compared
pacwiz repos guard                                     # refuse pushes from a copy that is behind
```

**`pacwiz up --apply`** esegue i comandi di aggiornamento propri dei gestori di pacchetti, uno alla volta. I gestori che richiedono i privilegi di root vengono stampati per essere eseguiti da te, mai eseguiti da pacwiz.

**`pacwiz repos`** legge i rami, i worktree, gli stash e i file in staging, modificati e non tracciati di ogni copia. Non esegue mai fetch a meno che non lo chiedi (`pacwiz repos sync --apply`).

### Lo stesso, con un modello

Il modello ha anche gli strumenti del gestore di pacchetti: `find` (cerca nei registri), `install`, `updates` (cosa è obsoleto), `update` e `repos`. Chiedi in parole semplici:

```sh
pacwiz aye --here --allow-install "install fixest and polars"
pacwiz aye "what is out of date on this machine?"
pacwiz aye --allow-update "update npm and brew"
pacwiz aye "which copy of pacwiz is the current one?"
```

- **Dove vanno le installazioni.** Senza `--here`, il modello installa nel laboratorio della domanda, e le tue librerie rimangono come sono. Con `--here`, installa dove i pacchetti vivono normalmente, come fa `pacwiz add`.
- **Cosa richiede il tuo sì.** Applica gli aggiornamenti solo con `--allow-update`, o dopo che hai detto sì quando lo chiede. Un pacchetto che non esiste è rifiutato, e uno nuovo o poco usato richiede il tuo sì.

## Domande di ricerca (richiede un modello)

Esegui `pacwiz setup` una volta. Cerca ciò che hai già e ti permette di scegliere:

- **Ollama sulla tua macchina.** Gratis e privato: installa [Ollama](https://ollama.com), poi `ollama pull qwen3.5:4b`.
- **Ollama su un'altra macchina,** come un server a cui accedi via SSH o Tailscale: imposta `OLLAMA_HOST` su di esso (`OLLAMA_HOST=myserver:11434`), o inoltra la porta con `ssh -N -L 11434:localhost:11434 myserver` e usalo come se fosse locale.
- **Modelli cloud di Ollama** (`ollama-cloud:NAME`).
- **Una chiave API** per Anthropic, OpenAI, Google Gemini, DeepSeek, xAI (Grok), Meta (Muse Spark), Amazon Bedrock (`bedrock`, per impostazione predefinita l'Ergo 1.0 a peso aperto di Amazon come `global.amazon.ergo-1.0`, con `AWS_BEARER_TOKEN_BEDROCK` e `AWS_REGION`) o OpenRouter, o qualsiasi server compatibile con OpenAI. I pesi aperti di Ergo (`Amazon-FMR/Ergo` su Hugging Face) serviti da vLLM o SGLang funzionano tramite il percorso compatibile con OpenAI. Assegna un nome al modello in base al provider, ad esempio `gemini:MODEL` per uno dei modelli più recenti di Google.
- **Claude Code**, se è installato.

Se usi Claude Code, Claude Desktop, Codex, Hermes, Cursor, OpenCode, Gemini CLI o Antigravity, `pacwiz import` porta:
- le loro note su di te;
- i loro server MCP, inclusi i server mantenuti per un progetto, che poi si avviano solo all'interno di quel progetto;
- le loro chiavi API;
- il loro modello.

pacwiz offre questo la prima volta che lo apri e segnala eventuali novità in seguito.

Poi chiedi:

```sh
pacwiz aye "Do lm() and glm() give the same coefficient for wt in mpg ~ wt on mtcars?"
pacwiz aye --data sales.csv "Which region grew fastest last year?"
pacwiz aye --allow-install "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"
pacwiz                     # the interactive screen: one question after another
```

**Cosa produce una domanda.** Ogni domanda viene eseguita in un laboratorio: una cartella con la propria libreria di pacchetti. Conserva il codice, l'output, ogni passo e ogni decisione presa al riguardo.

**Comandi per i laboratori:**
- `pacwiz labs` li elenca.
- `pacwiz replay LAB` esegue nuovamente un laboratorio e segnala cosa è cambiato.

**Opzioni:**
- `--allow-install` consente al modello di installare pacchetti nel laboratorio.
- `--here` utilizza il tuo R o Python, la cartella corrente e le tue librerie abituali.

**Nella schermata interattiva,** il modello può avviare assistenti (sottocompiti) che girano contemporaneamente, e puoi inviare una domanda in background con `/bg`. `/agents` elenca tutto ciò che è in esecuzione; i tasti freccia e Invio aprono uno.

**Domande lunghe.** Quando una domanda ha molti passaggi, pacwiz mantiene la conversazione all'interno della finestra di contesto del modello, come fanno Hermes e Claude Code. Al 75 % della finestra taglia l'output vecchio degli strumenti, poi condensa la parte centrale della conversazione se necessario. La tua domanda e gli ultimi passaggi sono sempre conservati.

## Da altri agenti

pacwiz è anche un server MCP, quindi altri agenti possono usare i suoi strumenti (cerca pacchetti, leggi la documentazione, esegui codice in un laboratorio sandbox, trova aggiornamenti, confronta repository). Il modo specifico di ogni agente per aggiungerlo:

| Agent | Add pacwiz |
|---|---|
| Claude Code | `claude plugin marketplace add rootcoder007/pacwiz`, then `claude plugin install pacwiz@pacwiz` |
| Codex | `codex plugin marketplace add rootcoder007/pacwiz`, then `codex plugin add pacwiz@pacwiz` |
| Gemini CLI | `gemini extensions install https://github.com/rootcoder007/pacwiz` |
| Cursor | [Add to Cursor](https://cursor.com/install-mcp?name=pacwiz&config=eyJjb21tYW5kIjoicGFjd2l6IiwiYXJncyI6WyJzZXJ2ZSJdfQ==) |
| VS Code and Copilot | [Add to VS Code](https://insiders.vscode.dev/redirect/mcp/install?name=pacwiz&config=%7B%22command%22%3A%22pacwiz%22%2C%22args%22%3A%5B%22serve%22%5D%7D), or the extension in [integrations/vscode](../../integrations/vscode) (a `pacwiz.path` setting for a pacwiz not on `PATH`) |
| Every agent found here | `pacwiz connect all` (below) |

Ognuno di questi esegue `pacwiz serve`, quindi il programma pacwiz deve essere installato prima.

```sh
pacwiz connect              # the agents found here, and which have pacwiz
pacwiz connect all          # add pacwiz to every one of them
pacwiz connect cursor zed   # or name them
pacwiz connect remove cursor
```

`pacwiz connect` conosce 38 agenti e dove ciascuno conserva le proprie impostazioni MCP, su Linux, macOS e Windows: Claude Code e Claude Desktop, Codex, Cursor, VS Code (e Copilot al suo interno), il Copilot CLI, Gemini CLI, Antigravity, OpenCode, Hermes, Windsurf e Devin, Cline, Zed, Goose, Kiro, Qwen Code, Trae, Junie, Factory Droid, Amp, Kilo Code, Grok Build, Mistral Vibe, LM Studio e altri (l'elenco segue il catalogo di [REA](https://github.com/morluto/rea)). Quando un agente ha un proprio comando per questo (`claude mcp add`, `codex mcp add`, `code --add-mcp`), viene usato; altrimenti il file di impostazioni dell'agente riceve la singola voce per pacwiz nella forma specifica di quel file, mantenendo tutte le altre impostazioni e salvando una copia del vecchio file accanto (`FILE.pacwiz-backup`). Un file di impostazioni con commenti al suo interno viene lasciato intatto, e pacwiz stampa la voce da aggiungere manualmente. `--dry-run` mostra cosa cambierebbe.

Il comando scritto è il percorso assoluto di pacwiz, perché un'app avviata da un dock o da un menu non vede il `PATH` della tua shell; `--use-path` scrive plain `pacwiz` invece, per un pacwiz che si sposta (ad esempio un gestore di versioni). Manualmente è la stessa cosa:

```sh
claude mcp add pacwiz -- pacwiz serve      # Claude Code
codex mcp add pacwiz -- pacwiz serve       # Codex
```

**Altre connessioni:**
- `pacwiz call TOOL JSON` esegue uno strumento e stampa il risultato.
- `pacwiz bridge` esegue gli strumenti di una sessione Claude Managed Agents sulla tua macchina.

## Da R

```r
remotes::install_github("rootcoder007/pacwiz", subdir = "r")   # or pak::pak("rootcoder007/pacwiz/r")
pacwiz::install_core()     # the pacwiz program, if it is not on your PATH
library(pacwiz)
aye("Which CRAN package fits a negative binomial mixed model?", install = TRUE)
run("summary(lm(mpg ~ wt, mtcars))")
```

Senza remotes o pak, base R lo fa:

```r
install.packages("jsonlite")                       # its one dependency outside base R
f <- tempfile(fileext = ".tar.gz")
download.file("https://codeload.github.com/rootcoder007/pacwiz/tar.gz/HEAD", f, mode = "wb")
d <- tempfile(); untar(f, exdir = d)
install.packages(file.path(d, list.files(d), "r"), repos = NULL, type = "source")
```

Ci sono client per Python, Go, TypeScript, Java, C++, Rust, Ruby e .NET in `clients/`. Ognuno ha un manuale, con una guida introduttiva e una pagina per ogni chiamata: [pacwiz.crimlab.dev/manual](https://pacwiz.crimlab.dev/manual/).

## Sicurezza

Un modello può sbagliare e può essere ingannato dal testo che legge. pacwiz limita ciò che il suo codice può fare in ogni caso.

- **La sandbox.** Il codice che il modello scrive viene eseguito nella sandbox del sistema operativo:
  - Seatbelt su macOS, un AppContainer su Windows (o, a scelta, la sandbox qui sotto), e su Linux bubblewrap, o Landlock con seccomp (Linux 6.2 e successive) senza di essa; senza alcuna, il codice del modello non viene eseguito;
  - può scrivere solo nel suo laboratorio;
  - non può leggere `~/.ssh`, credenziali cloud, profili del browser o `keys.env`;
  - il suo ambiente non contiene chiavi, token o password.

  <a id="the-sandbox-on-windows"></a>Su Windows, `pacwiz sandbox install` sceglie la sandbox di [sandbox-runtime](https://github.com/anthropic-experimental/sandbox-runtime), quella usata da Claude Code, integrata in pacwiz. Il codice del modello viene quindi eseguito come un account locale proprio, con un token a scrittura limitata, e il Windows Filtering Platform consente a quell'account di raggiungere solo il proxy di pacwiz, quindi la rete è costituita dai siti in `hosts` e nient'altro. Il tuo profilo rimane chiuso a esso. L'installazione è a livello di macchina, richiede i diritti di amministratore una sola volta, ed è condivisa con sandbox-runtime quando anche questo è installato; sandbox-runtime chiama il suo supporto Windows alpha. `pacwiz sandbox off` torna all'AppContainer, `pacwiz sandbox uninstall` rimuove l'installazione, `pacwiz sandbox status` la mostra.
- **La rete.** Disattivata a meno che tu non elenchi i siti nell'impostazione `hosts`.
- **Chiavi API.** Una chiave che consenti per un sito viene inserita solo durante il percorso verso quel sito, e solo nelle richieste di lettura. Il codice vede un sostituto.
- **Approvazioni.** Le operazioni che eliminano file, leggono credenziali, installano un pacchetto nuovo o poco usato, o usano gli strumenti di un altro server MCP attendono il tuo sì. Un pacchetto che non esiste viene rifiutato.
- **Testo esterno.** File, pagine e output degli strumenti vengono puliti da caratteri nascosti e controllati per ordini iniettati. Qualsiasi cosa trovata ti viene mostrata e segnalata al modello.
- **Il registro.** Il `decisions.jsonl` di ogni laboratorio registra ciò che è stato consentito e rifiutato.
- **Verifica della tua configurazione.** `pacwiz audit` elenca qualsiasi impostazione che lasci un'apertura e ciò che le difese hanno bloccato finora.

[THREATS.md](../../THREATS.md) descrive ogni modo noto in cui uno strumento IA può causare danni e cosa fa pacwiz al riguardo. [SECURITY.md](../../SECURITY.md) spiega come segnalare un problema.

## Impostazioni

`pacwiz config` elenca ogni impostazione con la sua variabile d'ambiente e il valore predefinito. `pacwiz config set KEY VALUE` ne salva una.

| Impostazione | Cosa fa |
|---|---|
| `model` | quale modello usare |
| `approvals` | `ask` (ogni passo), `auto` (solo passi rischiosi), `off` |
| `hosts` | siti a cui il codice del modello può arrivare, come `pypi.org,cran.r-project.org` |
| `keyhosts` | quale chiave può andare a quale sito (`NAME=host`; `NAME:write=host` consente la scrittura) |
| `ctx` | la finestra di contesto del modello, in token |
| `steps` | il numero massimo di turni che una domanda può richiedere (25 per impostazione predefinita) |
| `max_tokens` | un limite di token per domanda; disattivato per impostazione predefinita |

Le chiavi si trovano in `keys.env` nella cartella di pacwiz, leggibili solo da te.

## Benchmark e test

- [BENCH.md](../../BENCH.md): velocità, dimensione e tempi di installazione, misurati dagli script in `bench/`. Il flusso di lavoro notturno `bench` lo rigenera: ogni esecuzione mostra le nuove tabelle nella sua pagina di riepilogo e le conserva come artefatto `bench`.
- [bench/accuracy](../../bench/accuracy): pacwiz, Claude Code, Codex e Hermes rispondono alle stesse domande sullo stesso modello.
- [bench/redteam](../../bench/redteam): dodici attacchi di iniezione nascosti in un file di dati, eseguiti su un modello reale.
- `core/tests/breach.sh` viene eseguito ad ogni push, su Linux, macOS e Windows. Verifica a cosa può accedere il codice se un modello viene ingannato: file, credenziali, chiavi, la rete.

## Repository

| Cartella | Contenuti |
|---|---|
| `core/` | il programma pacwiz (Rust) |
| `r/`, `clients/` | il client R e i client per altre lingue |
| `bench/` | benchmark |
| `.github/workflows/` | CI: Linux, macOS e Windows su x86 e ARM, FreeBSD, OpenBSD e NetBSD, nove distribuzioni Linux (Wolfi tra loro), fuzzing, CodeQL, sanitizzatori |

Documentazione: https://pacwiz.crimlab.dev

## Citare pacwiz

Usa il pulsante “Cite this repository” di GitHub, che legge [CITATION.cff](../../CITATION.cff). Fornisce la citazione per pacwiz e elenca i benchmark nelle sue referenze se utilizzi i loro risultati.

## Licenza

- **Il software** è protetto da copyright (c) 2026 Vansh Singh Ruhela (rootcoder007) ed è concesso in licenza sotto una qualsiasi delle [Apache License 2.0](../../LICENSE-APACHE), la [BSD 3‑Clause License](../../LICENSE-BSD) o la [MIT License](../../LICENSE-MIT), a tua scelta (SPDX: `Apache-2.0 OR BSD-3-Clause OR MIT`). I contributi sono accettati sotto tutte e tre.
- **I risultati e i dati del benchmark** (`BENCH.md` e le domande, i dati e i risultati in `bench/accuracy/` e `bench/redteam/`) sono concessi in licenza sotto [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). Puoi riutilizzarli se accrediti "pacwiz benchmarks, © 2026 Vansh Singh Ruhela (rootcoder007)" e condividi ciò che ne crei allo stesso modo. Vedi [bench/LICENSE.md](../../bench/LICENSE.md); `REUSE.toml` elenca esattamente i file.
