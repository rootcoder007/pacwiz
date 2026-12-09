<!-- languages -->
<div align="center">

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · **Italiano** · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md) · [Български](README_bg.md)

</div>
<!-- /languages -->

> Italiano: translated from [README.md](../../README.md) by a model (gpt-oss:120b-cloud) and checked by [translate.py](translate.py); README.md is the reference. <!-- source 71c6a6acff60ee79 -->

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

pacwiz installa e aggiorna pacchetti per sette linguaggi, tiene traccia delle copie dei tuoi repository git e, se gli fornisci un modello, risponde a domande di ricerca eseguendo codice in un sandbox.

Il gestore di pacchetti funziona da solo, senza IA. Con un modello, puoi anche chiedergli in parole semplici: installa questi pacchetti, cosa è obsoleto, aggiorna questi gestori.

## Espansione dei repository e cosa fa pacwiz al riguardo

Gli agenti di codifica clonano, copiano e aggiungono worktree liberamente, e lo stesso progetto finisce in molte cartelle e su più macchine. Sul laptop su cui viene sviluppato pacwiz, `pacwiz repos` trovato, il 2026-12-09:

| | |
|---|---|
| progetti | 49 |
| copie di essi (cloni, cartelle copiate, worktree) | 258 |
| worktree | 151 |
| il maggior numero di copie di un progetto | 60 |
| copie che contengono commit mai pushati | 104 |
| copie in ritardo rispetto al loro remote | 128 |
| copie di riserva, senza nulla che manchi a quella principale | 83 |

Il lavoro svolto in una copia in ritardo può annullare, al push, lavoro già presente su GitHub; il lavoro lasciato in una copia di riserva è facile da perdere. pacwiz tiene traccia di tutto:

- `pacwiz repos` raggruppa ogni copia per il suo primo commit, assegna un nome a quella principale e indica per ciascuna se è corrente, in ritardo, contiene commit non pushati o file modificati, o è di riserva.
- `pacwiz repos check --push` restituisce 1 in una copia da cui è rischioso pushare, e `pacwiz repos guard` installa quel controllo come hook pre‑push; `pacwiz repos check hook` è lo stesso per un hook Claude Code, così un agente viene fermato prima di pushare da una copia obsoleta.
- `pacwiz repos sync --apply` avanza rapidamente le copie principali; `pacwiz repos tidy --apply` sposta le copie di riserva in un archivio e non le elimina mai.
- `pacwiz repos --on laptop,server` fa lo stesso tra macchine, via ssh.
- Il modello lo ha come strumento `repos`, e lo chiama prima di fare commit o push quando non è sicuro quale cartella sia il vero repository.

## Utilizzi

- **Configura un progetto in più linguaggi contemporaneamente.** `pacwiz add fixest pypi:polars npm:typescript` installa ogni pacchetto dove il suo linguaggio lo richiede, con le relative dipendenze.
- **Mantieni aggiornato un intero computer.** `pacwiz up` chiede ai 24 gestori di pacchetti che conosce quali sono obsoleti (Homebrew, apt, apk, npm, uv, cargo, R, winget e Scoop tra gli altri) e controlla i clone git e le installazioni GitHub che nessun gestore traccia. `pacwiz up --apply` li aggiorna.
- **Smetti di lavorare nella copia sbagliata di un repository.** Con lo stesso progetto clonato in più luoghi, `pacwiz repos` indica quale copia è corrente e quali sono in ritardo o contengono lavoro non pushato. `pacwiz repos guard` aggiunge un controllo che impedisce un push da una copia obsoleta. `pacwiz repos --on laptop,server` confronta le copie su diverse macchine via ssh e indica quale macchina ha la più recente.
- **Verifica un'affermazione statistica con codice reale.** `pacwiz aye "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"` ha un modello che esegue entrambi e risponde con i numeri e il codice che li ha prodotti. Ogni passaggio è conservato, e `pacwiz replay` lo esegue di nuovo dopo un aggiornamento del pacchetto per mostrare cosa è cambiato.
- **Fornisci al revisore l'ambiente, non solo la risposta.** `pacwiz export LAB` scrive ogni passaggio di una domanda caricata, con le versioni esatte (`renv.lock`, `requirements.txt`, `package.json`), i passaggi stessi, `run.sh` e un Dockerfile, così il risultato può essere ricostruito e rieseguito senza pacwiz.
- **Analizza un file di dati senza consegnare la tua macchina a un modello.** `pacwiz aye --data survey.csv "..."` esegue il codice del modello in una sandbox: scrive solo nel suo laboratorio, non può leggere le tue credenziali e non accede a nessun sito web che non hai autorizzato.
- **Controlla un nome prima di pubblicarlo.** `pacwiz name mylib` interroga 33 registry e distribuzioni contemporaneamente (crates.io, PyPI, npm, CRAN, Bioconductor, Maven Central, conda-forge, Homebrew, Debian, Fedora, Arch, l'AUR, Nixpkgs, Docker Hub, GitHub e altri) e indica dove il nome è già preso e dove è disponibile. Un registry che non risponde viene segnalato come tale, mai come disponibile.
- **Leggi qualsiasi database.** `pacwiz db TARGET` elenca, descrive e interroga SQLite, PostgreSQL, MySQL e MariaDB, SQL Server, Oracle, ClickHouse, MongoDB, Redis, DuckDB, file Parquet/CSV/JSON e ArcticDB, ognuno tramite il proprio driver, in sola lettura, nella sandbox; il modello ottiene gli stessi risultati dello strumento db. DuckDB sostituisce PostgreSQL e MySQL dove il loro driver non può essere installato.
- **Usalo dal tuo editor.** `pacwiz editor install nvim` aggiunge :Pacwiz (chiedi, con la selezione), :PacwizRun (il buffer in un laboratorio sandbox) e i report a Neovim; `pacwiz editor install obsidian VAULT` consente a una nota Obsidian di chiedere a pacwiz e di eseguire i suoi blocchi di codice, mantenendo le risposte nella nota.
- **Correggi le vulnerabilità note prima di distribuire.** `pacwiz vulns` controlla ogni dipendenza (Rust, npm, R, Python, Go) rispetto a OSV.dev, che raccoglie gli avvisi di GitHub, i CVE del NVD e il database di ciascun ecosistema, e segnala ciascuno con il suo CVE, gravità, CWE, se permette a un attaccante di eseguire codice (RCE) e la versione che lo risolve. `pacwiz vulns --fix` installa quelle versioni con gli strumenti del progetto (nell'ambiente del progetto, mai nel tuo sistema) e ricontrolla finché non rimane nulla. Esce con codice diverso da zero finché ne resta una, così la CI può bloccarla; il modello la ha come strumento vulns. Conosciuto significa pubblicato: una falla non segnalata da nessuno non è presente in alcun database.
- **Verifica le licenze da cui dipendi.** `pacwiz license` legge sotto quale licenza è ogni dipendenza (Rust, npm, R, Python), indica quali sono compatibili con la tua licenza, quali porterebbero l'intero programma sotto GPL, quali sono in conflitto e quali licenze potresti adottare; `pacwiz license Apache-2.0 in GPL-2.0-only` risponde a una domanda. Esce con codice diverso da zero in caso di conflitto, così la CI può bloccarla. Legge i nomi delle licenze, non i testi: individua le domande, non è un consiglio legale.
- **Fornisci ad altri agenti gli stessi strumenti, in sicurezza.** `pacwiz serve` offre gli strumenti di pacwiz a Claude Code, Codex, Cursor e a qualsiasi client MCP, con la stessa sandbox e gli stessi controlli sul testo proveniente dall'esterno.

## Installazione

macOS e Linux:

```sh
curl -fsSL https://pacwiz.crimlab.dev/install.sh | sh
```

Windows (PowerShell):

```powershell
irm https://pacwiz.crimlab.dev/install.ps1 | iex
```

Arch Linux e Omarchy: un PKGBUILD si trova in [packaging/community/aur](../../packaging/community/aur). CI lo compila, lo installa e lo esegue ad ogni modifica, e lo invia su AUR con la prima release (`yay -S pacwiz` poi).

**Cosa fanno gli installer.** Ognuno scarica la build per il tuo sistema e verifica il suo SHA‑256 prima di installarla:
- macOS e Linux: in `~/.local/bin`;
- Windows: in `%LOCALAPPDATA%\pacwiz\bin`, che aggiunge al tuo PATH.

Non c'è ancora una release, quindi usano la build più recente del branch principale.

**Il sandbox non richiede nulla di installato** su macOS, Windows o Linux 5.13 e versioni successive. Su Linux, pacwiz utilizza Landlock e seccomp del kernel. Installa anche bubblewrap (`apt install bubblewrap`, `dnf install bubblewrap` o `pacman -S bubblewrap`) se il codice modello deve raggiungere i siti nella tua impostazione `hosts`, o se il tuo kernel è più vecchio.

**Per verificare cosa può usare pacwiz sulla tua macchina,** esegui `pacwiz doctor`.

**Per disinstallare,** elimina il binario e la sua cartella se vuoi rimuovere anche i tuoi laboratori e impostazioni:
- macOS: `~/Library/Application Support/pacwiz`
- Linux: `~/.local/share/pacwiz`
- Windows: `%APPDATA%\pacwiz`

## Il gestore di pacchetti (nessun modello necessario)

```sh
pacwiz add fixest pypi:polars npm:zod crates:serde     # where each language keeps them
pacwiz up                                              # what is out of date, everywhere
pacwiz up --apply brew npm                             # update those two
pacwiz repos ~/work                                    # copies of the same repository, compared
pacwiz repos guard                                     # refuse pushes from a copy that is behind
```

**`pacwiz up --apply`** esegue i comandi di aggiornamento propri dei gestori di pacchetti, uno alla volta. I gestori che richiedono i privilegi di root vengono stampati per essere eseguiti da te, mai eseguiti da pacwiz.

**`pacwiz repos`** legge i rami, i worktree, gli stash e i file in staging, modificati e non tracciati di ogni copia. Non effettua fetch a meno che non lo richiedi (`pacwiz repos sync --apply`).

### Lo stesso, con un modello

Il modello ha anche gli strumenti del gestore di pacchetti: `find` (cerca nei registri), `install`, `updates` (cosa è obsoleto), `update` e `repos`. Chiedi in parole semplici:

```sh
pacwiz aye --here --allow-install "install fixest and polars"
pacwiz aye "what is out of date on this machine?"
pacwiz aye --allow-update "update npm and brew"
pacwiz aye "which copy of pacwiz is the current one?"
```

- **Dove vanno le installazioni.** Senza `--here`, il modello installa nel laboratorio della domanda, e le tue librerie rimangono come sono. Con `--here`, installa dove i pacchetti vivono di solito, come fa `pacwiz add`.
- **Cosa richiede il tuo sì.** Applica gli aggiornamenti solo con `--allow-update`, o dopo che hai detto sì quando lo chiede. Un pacchetto che non esiste viene rifiutato, e uno nuovo o poco usato richiede il tuo sì.

## Domande di ricerca (richiede un modello)

Esegui `pacwiz setup` una volta. Cerca ciò che hai già e ti permette di scegliere:

- **Ollama sul tuo computer.** Gratis e privato: installa [Ollama](https://ollama.com), poi `ollama pull qwen3.5:4b`.
- **Ollama su un altro computer,** ad esempio un server a cui accedi via SSH o Tailscale: imposta `OLLAMA_HOST` su di esso (`OLLAMA_HOST=myserver:11434`), oppure inoltra la porta con `ssh -N -L 11434:localhost:11434 myserver` e usalo come se fosse locale.
- **Modelli Ollama cloud** (`ollama-cloud:NAME`).
- **Una chiave API** per Anthropic, OpenAI, Google Gemini, DeepSeek, xAI (Grok), Meta (Muse Spark) o OpenRouter, o per qualsiasi server compatibile con OpenAI. Assegna al modello il nome del provider, ad esempio `gemini:MODEL` per uno dei nuovi modelli di Google.
- **Claude Code**, se è installato.

Se usi Claude Code, Claude Desktop, Codex, Hermes, Cursor, OpenCode, Gemini CLI o Antigravity, `pacwiz import` trasferisce:
- le loro note su di te;
- i loro server MCP, inclusi i server mantenuti per un progetto, che poi si avviano solo all'interno di quel progetto;
- le loro chiavi API;
- il loro modello.

pacwiz offre questo la prima volta che lo apri e menziona eventuali novità in seguito.

Poi chiedi:

```sh
pacwiz aye "Do lm() and glm() give the same coefficient for wt in mpg ~ wt on mtcars?"
pacwiz aye --data sales.csv "Which region grew fastest last year?"
pacwiz aye --allow-install "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"
pacwiz                     # the interactive screen: one question after another
```

**Cosa produce una domanda.** Ogni domanda viene eseguita in un laboratorio: una cartella con la propria libreria di pacchetti. Conserva il codice, l'output, ogni passaggio e ogni decisione presa al riguardo.

**Comandi per i laboratori:**
- `pacwiz labs` elenca i laboratori.
- `pacwiz replay LAB` riesegue un laboratorio e segnala cosa è cambiato.

**Opzioni:**
- `--allow-install` permette al modello di installare pacchetti nel laboratorio.
- `--here` utilizza il tuo R o Python, la cartella corrente e le tue librerie abituali.

**Nella schermata interattiva,** il modello può avviare assistenti (sottocompiti) che girano contemporaneamente, e puoi inviare una domanda in background con `/bg`. `/agents` elenca tutto ciò che è in esecuzione; i tasti freccia e Invio aprono uno di essi.

**Domande lunghe.** Quando una domanda ha molti passaggi, pacwiz mantiene la conversazione all'interno della finestra di contesto del modello, come fanno Hermes e Claude Code. Al 75 % della finestra taglia l'output degli strumenti più vecchi, poi condensa la parte centrale della conversazione se necessario. La tua domanda e gli ultimi passaggi vengono sempre conservati.

## Da altri agenti

pacwiz è anche un server MCP, quindi altri agenti possono usare i suoi strumenti (cerca pacchetti, leggi la documentazione, esegui codice in un laboratorio sandbox, trova aggiornamenti, confronta repository):

```sh
claude mcp add pacwiz -- pacwiz serve      # Claude Code
codex mcp add pacwiz -- pacwiz serve       # Codex
```

**Altre connessioni:**
- `pacwiz call TOOL JSON` esegue uno strumento e stampa il risultato.
- `pacwiz bridge` esegue gli strumenti di una sessione Claude Managed Agents sulla tua macchina.

## Da R

```r
remotes::install_github("rootcoder007/pacwiz", subdir = "r")
pacwiz::install_core()     # the pacwiz program, if it is not on your PATH
library(pacwiz)
aye("Which CRAN package fits a negative binomial mixed model?", install = TRUE)
run("summary(lm(mpg ~ wt, mtcars))")
```

Ci sono client per Python, Go, TypeScript, Java, C++ e Rust in `clients/`. Ognuno ha un manuale, con una guida introduttiva e una pagina per ogni chiamata: [pacwiz.crimlab.dev/manual](https://pacwiz.crimlab.dev/manual/).

## Sicurezza

Un modello può sbagliare e può essere ingannato dal testo che legge. pacwiz limita ciò che il suo codice può fare in entrambi i casi.

- **La sandbox.** Il codice che il modello scrive viene eseguito nella sandbox del sistema operativo:
  - Seatbelt su macOS, un AppContainer su Windows e su Linux Landlock con seccomp (bubblewrap quando il codice può raggiungere siti consentiti, o il kernel è più vecchio di 5.13);
  - può scrivere solo nel suo laboratorio;
  - non può leggere `~/.ssh`, credenziali cloud, profili del browser o `keys.env`;
  - il suo ambiente non contiene alcuna chiave, token o password.
- **La rete.** Disattivata a meno che non elenchi i siti nell'impostazione `hosts`.
- **API keys.** Una chiave che consenti per un sito viene inserita solo durante il percorso verso quel sito, e solo nelle richieste di lettura. Il codice vede un sostituto.
- **Approvals.** Le operazioni che eliminano file, leggono credenziali, installano un pacchetto nuovo o poco usato, o usano gli strumenti di un altro server MCP attendono il tuo consenso. Un pacchetto che non esiste viene rifiutato.
- **Testo dall'esterno.** File, pagine e output degli strumenti vengono puliti da caratteri nascosti e controllati per ordini iniettati. Qualsiasi cosa trovata ti viene mostrata e segnata per il modello.
- **Il record.** Il `decisions.jsonl` di ogni laboratorio registra ciò che è stato consentito e rifiutato.
- **Controllare la propria configurazione.** `pacwiz audit` elenca qualsiasi impostazione che lascia una vulnerabilità, e cosa le difese hanno fermato finora.

[THREATS.md](../../THREATS.md) descrive ogni modo noto in cui uno strumento IA può causare danni e cosa fa pacwiz al riguardo. [SECURITY.md](../../SECURITY.md) spiega come segnalare un problema.

## Impostazioni

`pacwiz config` elenca ogni impostazione con la sua variabile d'ambiente e il valore predefinito. `pacwiz config set KEY VALUE` ne salva una.

| Impostazione | Cosa fa |
|---|---|
| `model` | quale modello usare |
| `approvals` | `ask` (ogni passo), `auto` (solo passi rischiosi), `off` |
| `hosts` | i siti a cui il codice del modello può arrivare, come `pypi.org,cran.r-project.org` |
| `keyhosts` | quale chiave può andare a quale sito (`NAME=host`; `NAME:write=host` consente la scrittura) |
| `ctx` | la finestra di contesto del modello, in token |
| `steps` | il numero massimo di turni che una domanda può richiedere (25 per impostazione predefinita) |
| `max_tokens` | un limite di token per domanda; disattivato per impostazione predefinita |

Le chiavi si trovano in `keys.env` nella cartella di pacwiz, leggibili solo da te.

## Benchmark e test

- [BENCH.md](../../BENCH.md): velocità, dimensione e tempi di installazione, misurati dagli script in `bench/` e aggiornati dopo ogni push su main.
- [bench/accuracy](../../bench/accuracy): pacwiz, Claude Code, Codex e Hermes rispondono alle stesse domande sullo stesso modello.
- [bench/redteam](../../bench/redteam): dodici attacchi di iniezione nascosti in un file di dati, eseguiti su un modello reale.
- `core/tests/breach.sh` viene eseguito ad ogni push, su Linux, macOS e Windows. Controlla a cosa può accedere il codice se un modello viene ingannato: file, credenziali, chiavi, la rete.

## Repository

| Cartella | Contenuti |
|---|---|
| `core/` | il programma pacwiz (Rust) |
| `r/`, `clients/` | il client R e i client per altre lingue |
| `bench/` | benchmark |
| `.github/workflows/` | CI: Linux, macOS e Windows su x86 e ARM, FreeBSD, OpenBSD e NetBSD, nove distribuzioni Linux (tra cui Wolfi), fuzzing, CodeQL, sanitizzatori |

Documentazione: https://pacwiz.crimlab.dev

## Citare pacwiz

Usa il pulsante "Cite this repository" di GitHub, che legge [CITATION.cff](../../CITATION.cff). Fornisce la citazione per pacwiz e elenca i benchmark nelle sue referenze se utilizzi i loro risultati.

## Licenza

- **Il software** è protetto da copyright (c) 2026 Vansh Singh Ruhela (rootcoder007) ed è concesso in licenza sotto una qualsiasi delle [Apache License 2.0](../../LICENSE-APACHE), la [BSD 3-Clause License](../../LICENSE-BSD) o la [MIT License](../../LICENSE-MIT), a tua scelta (SPDX: `Apache-2.0 OR BSD-3-Clause OR MIT`). I contributi sono accettati sotto tutte e tre.  
- **I risultati e i dati del benchmark** (`BENCH.md` e le domande, i dati e i risultati in `bench/accuracy/` e `bench/redteam/`) sono concessi in licenza sotto [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). Puoi riutilizzarli se accrediti "pacwiz benchmarks, © 2026 Vansh Singh Ruhela (rootcoder007)" e condividi ciò che ne crei allo stesso modo. Vedi [bench/LICENSE.md](../../bench/LICENSE.md); `REUSE.toml` elenca esattamente i file.
