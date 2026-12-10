<!-- languages -->
<div align="center">

<sub>[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · **Français** · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md) · [Български](README_bg.md)</sub>

</div>
<!-- /languages -->

> Français: translated from [README.md](../../README.md) by a model (gpt-oss:120b-cloud) and checked by [translate.py](translate.py); README.md is the reference. <!-- source ac4a06f0f14ae567 -->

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

pacwiz installe et met à jour des paquets pour sept langages, garde une trace des copies de vos dépôts git, et, si vous lui fournissez un modèle, répond aux questions de recherche en exécutant du code dans un bac à sable.

Le gestionnaire de paquets fonctionne seul, sans IA. Avec un modèle, vous pouvez également le demander en termes simples : installer ces paquets, quels sont obsolètes, mettre à jour ces gestionnaires.

## Prolifération des dépôts, et ce que pacwiz fait à ce sujet

Les agents de codage clonent, copient et ajoutent des worktrees librement, et le même projet finit dans de nombreux dossiers et sur plusieurs machines. Sur la machine sur laquelle pacwiz est développé, `pacwiz repos` trouvé, le 2026-12-09 :

| | |
|---|---|
| projets | 49 |
| copies d'entre eux (clones, dossiers copiés, worktrees) | 258 |
| worktrees | 151 |
| le plus grand nombre de copies d'un projet | 60 |
| copies contenant des commits qui n'ont jamais été poussés | 104 |
| copies en retard par rapport à leur remote | 128 |
| copies de rechange, sans rien que la principale n'ait | 83 |

- `pacwiz repos` regroupe chaque copie par son premier commit, nomme la principale, et indique pour chacune si elle est à jour, en retard, contient des commits non poussés ou des fichiers modifiés, ou est de rechange.  
- `pacwiz repos check --push` renvoie 1 dans une copie dont il est risqué de pousser, et `pacwiz repos guard` installe cette vérification comme hook pre‑push ; `pacwiz repos check hook` fait de même pour un hook Claude Code, ainsi un agent est arrêté avant de pousser depuis une copie obsolète.  
- `pacwiz repos sync --apply` avance rapidement les copies principales ; `pacwiz repos tidy --apply` déplace les copies de rechange vers un grenier et ne les supprime jamais.  
- `pacwiz repos --on machine1,machine2` fait de même entre les machines, via ssh.  
- Le modèle l’a comme outil `repos`, et l’appelle avant de committer ou pousser lorsqu’il n’est pas sûr du dossier qui constitue le véritable dépôt.

## Utilisations

- **Configurer un projet dans plusieurs langages à la fois.** `pacwiz add fixest pypi:polars npm:typescript` installe chaque paquet là où son propre langage l’attend, avec ses dépendances. Un paquet déjà présent mais plus ancien que sa dernière version (CRAN, r‑universe, GitHub, PyPI, npm, crates.io, Go, RubyGems) est mis à jour, et pacwiz l’indique, au lieu de conserver l’ancienne copie parce qu’un autre paquet est installé. Leurs dépendances qui ont une version plus récente (R et Python) sont listées et proposées également ; `pacwiz add --deps` les met à jour sans demander.

- **Maintenir une machine entière à jour.** `pacwiz up` interroge les 24 gestionnaires de paquets qu’il connaît pour savoir ce qui est obsolète (Homebrew, apt, apk, npm, uv, cargo, R, winget et Scoop parmi eux), et vérifie les clones git et les installations GitHub qu’aucun gestionnaire ne suit. `pacwiz up --apply` les met à jour.

- **Éviter de travailler dans la mauvaise copie d’un dépôt.** Avec le même projet cloné à plusieurs endroits, `pacwiz repos` indique quelle copie est à jour et lesquelles sont en retard ou contiennent du travail non poussé. `pacwiz repos guard` ajoute une vérification qui empêche un push depuis une copie obsolète. `pacwiz repos --on machine1,machine2` compare les copies sur plusieurs machines via ssh et indique quelle machine possède la version la plus récente.

- **Vérifier une affirmation statistique avec du code réel.** `pacwiz aye "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"` possède un modèle qui s’exécute et répond avec les chiffres et le code qui les a produits. Chaque étape est conservée, et `pacwiz replay` le relance après une mise à jour de paquet pour montrer ce qui a changé.

- **Fournir à un relecteur l’environnement, pas seulement la réponse.** `pacwiz export LAB` écrit ce que chaque étape d’une question a chargé, aux versions exactes (`renv.lock`, `requirements.txt`, `package.json`), les étapes elles‑mêmes, `run.sh` et un Dockerfile, afin que le résultat puisse être reconstruit et réexécuté sans pacwiz.

- **Analyser un fichier de données sans remettre votre machine à un modèle.** `pacwiz aye --data survey.csv "..."` exécute le code du modèle dans un bac à sable : il n’écrit que dans son laboratoire, ne peut pas lire vos identifiants, et n’accède à aucun site que vous n’avez pas autorisé.

- **Vérifier un nom avant de le publier.** `pacwiz name mylib` interroge 33 registres et distributions en même temps (crates.io, PyPI, npm, CRAN, Bioconductor, Maven Central, conda‑forge, Homebrew, Debian, Fedora, Arch, l’AUR, Nixpkgs, Docker Hub, GitHub et plus) et indique où le nom est déjà pris et où il est libre. Un registre qui ne répond pas est signalé comme tel, jamais comme libre.

- **Lire n’importe quelle base de données.** `pacwiz db TARGET` liste, décrit et interroge SQLite, PostgreSQL, MySQL et MariaDB, SQL Server, Oracle, ClickHouse, MongoDB, Redis, DuckDB, les fichiers Parquet/CSV/JSON et ArcticDB, chacun via son propre pilote, en lecture‑seule, dans le bac à sable ; le modèle obtient le même résultat que l’outil de base de données. DuckDB remplace PostgreSQL et MySQL lorsque leurs pilotes ne s’installent pas.

- **L’utiliser depuis votre éditeur.** `pacwiz editor install nvim` ajoute :Pacwiz (demander, avec sélection), :PacwizRun (le tampon dans un laboratoire sandbox) et les rapports à Neovim ; `pacwiz editor install obsidian VAULT` permet à une note Obsidian de demander pacwiz et d’exécuter ses blocs de code, les réponses étant conservées dans la note.

- **Corriger les vulnérabilités connues avant de livrer.** `pacwiz vulns` examine chaque dépendance (Rust, npm, R, Python, Ruby, .NET, Go) contre OSV.dev : ce que les fichiers lock indiquent, dans le dossier et tous les sous‑dossiers (Cargo.lock, package‑lock.json, fichiers requirements, Gemfile.lock, packages.lock.json, go.sum, renv.lock), jamais ce que cette machine a installé. OSV.dev agrège les avis de GitHub, les CVE du NVD et les bases de données propres à chaque écosystème ; chaque résultat comprend son CVE, sa sévérité, son CWE, si cela permet une exécution de code (RCE) et la version qui corrige le problème. `pacwiz vulns --fix` installe ces versions avec les outils du projet (dans l’environnement du projet, jamais dans le vôtre) et revérifie jusqu’à ce qu’il ne reste rien. Il renvoie un code de sortie non nul tant qu’il reste une vulnérabilité, de sorte que le CI puisse s’en servir comme garde ; le modèle le possède comme outil de vulnérabilités. `pacwiz vulns --code` lit votre propre code à la place, avec les règles de sécurité Semgrep pour neuf langages et les règles pacwiz pour le code R, Python et Go qui encapsule une bibliothèque crypto C (longueurs de clé et de tampon non vérifiées, le défaut trouvé dans rmorie) ; Semgrep lit le code sans l’exécuter, et pacwiz l’installe dans son propre dossier depuis une liste verrouillée par hash. « Connu » signifie publié : un défaut dont personne n’a parlé n’apparaît dans aucune base de données.

- **Examiner un paquet R comme le font les réviseurs rOpenSci et CRAN.** `pacwiz review` exécute goodpractice (R CMD check, couverture de tests ligne par ligne, complexité, linters de lintr, orthographe et ses conseils) et, pour un paquet soumis aux standards logiciels statistiques de rOpenSci (étiquettes `@srrstats`), la vérification srr que chaque norme est respectée. Les outils et les dépendances du paquet sont placés dans la propre bibliothèque de pacwiz, aux versions actuelles, jamais dans la vôtre. Il renvoie un code de sortie non nul tant qu’il reste quelque chose à corriger, de sorte que le CI puisse s’en servir comme garde. Les tests et exemples du paquet s’exécutent, comme vous : c’est pour vos propres paquets, donc ce n’est pas un outil que le modèle peut appeler.

- **Vérifier les licences dont vous dépendez.** `pacwiz license` lit sous quelles licences chaque dépendance est distribuée (Rust, npm, R, Python), indique lesquelles sont compatibles avec votre licence, lesquelles imposeraient le GPL à l’ensemble du programme, lesquelles sont en conflit, et quelles licences vous pourriez adopter ; `pacwiz license Apache-2.0 in GPL-2.0-only` répond à une question. Il renvoie un code de sortie non nul en cas de conflit, de sorte que le CI puisse s’en servir comme garde. Il lit les noms de licences, pas les textes : il trouve les questions, ce n’est pas un avis juridique.

- **Donner aux autres agents les mêmes outils, en toute sécurité.** `pacwiz serve` propose les outils de pacwiz à Claude Code, Codex, Cursor et à tout client MCP, avec le même bac à sable et les mêmes vérifications sur le texte provenant de l’extérieur. Dans l’autre sens, `pacwiz mcp add rea` donne au modèle de pacwiz les outils de rétro‑ingénierie de REA](https://github.com/morluto/rea), et `pacwiz mcp add sculta` les outils de modélisation 3D de Sculta](https://github.com/wrong-nebula/sculta) ; tout serveur MCP peut être ajouté de la même façon.

## Exigences

| | |
|---|---|
| **Systèmes** | Linux (x86_64, aarch64 ; glibc ou musl), macOS (Apple silicon, Intel), Windows (x86_64, arm64) : prêt à l'emploi. FreeBSD, OpenBSD et NetBSD : construits à partir du code source par l'installateur (les builds CI testent les trois). |
| **Bac à sable** | Rien à installer sur macOS (Seatbelt), Windows (AppContainer) ou Linux 6.2 et ultérieur (Landlock et seccomp). Sur Linux, pacwiz utilise bubblewrap lorsqu'il est installé, et en a besoin pour que le code modèle atteigne les sites dans votre `hosts` paramètre ou sur un noyau plus ancien. Sans bac à sable fonctionnel, le code modèle ne s'exécute pas (`PACWIZ_SANDBOX=off` l'exécute sans). Sur Windows, accéder aux sites autorisés nécessite une exemption de bouclage unique, qui requiert un administrateur. |
| **Un modèle** (only for questions) | Ollama, sur votre machine ou une autre ; ou une clé API pour Anthropic, OpenAI, Google Gemini, DeepSeek, xAI Grok, Meta Muse, Amazon Bedrock (Ergo à poids ouvert d'Amazon) ou OpenRouter ; ou Claude Code. Le gestionnaire de paquets, `repos`, `name`, `license`, `vulns` et `db` n'en nécessite aucun. |
| **Langages** (only those you use) | R 4.1+ ; Python 3.9+ (uv rend les installations plus rapides) ; Node.js 22.6+ (TypeScript s'exécute nativement à partir de 22.6) ; Go ; Rust ; Java (un JDK, pour l'agent proxy) ; Ruby. `git` pour `pacwiz repos`, `ssh` pour `--on`. |
| **Clients** | R 4.1+, Python 3.9+, Node.js 22.6+, Go 1.26+, Java 11+, C++17, Rust 1.80+, Ruby 3.1+, .NET 8+, chacun avec le programme pacwiz sur `PATH`. |
| **Compilation à partir du code source** | Rust 1.88+ (`cargo`), et `git` ou un outil de téléchargement. |

`pacwiz doctor` indique ce qu'il a trouvé sur votre machine.

## Installation

macOS et Linux :

```sh
curl -fsSL https://pacwiz.crimlab.dev/install.sh | sh
```

Pas de curl ? Même chose avec wget (busybox fonctionne aussi), et l'installateur télécharge ensuite avec wget :

```sh
wget -qO- https://pacwiz.crimlab.dev/install.sh | sh
```

Windows (PowerShell) :

```powershell
irm https://pacwiz.crimlab.dev/install.ps1 | iex
```

Depuis `cmd`, ou lorsque les scripts ne peuvent pas s'exécuter depuis un pipe (`curl.exe` est fourni avec Windows 10 et versions ultérieures) :

```bat
curl.exe -fsSLo install.ps1 https://pacwiz.crimlab.dev/install.ps1
powershell -ExecutionPolicy Bypass -File install.ps1
```

**Manuellement, sans aucun outil de téléchargement :** prenez le fichier pour votre système depuis le [nouveau build](https://github.com/rootcoder007/pacwiz/releases/tag/dev) dans un navigateur (`pacwiz-linux-x86_64`, `pacwiz-macos-aarch64`, `pacwiz-windows-x86_64.exe`, etc.), avec son `.sha256`, vérifiez‑le (`sha256sum pacwiz-linux-x86_64`, `shasum -a 256` sur macOS, `Get-FileHash` sur Windows), rendez‑le exécutable (`chmod +x`) et placez‑le dans votre `PATH` sous le nom `pacwiz`. Chaque fichier possède également un bundle Sigstore (`.sigstore.json`) pour `cosign verify-blob`.

**Depuis les sources** (Rust 1.88 + ): `cargo install --locked --git https://github.com/rootcoder007/pacwiz pacwiz`.

Arch Linux et Omarchy : un PKGBUILD se trouve dans [packaging/community/aur](../../packaging/community/aur). le CI le construit, l’installe et l’exécute à chaque modification.

**Ce que font les installateurs.** Chaque installateur télécharge le build pour votre système et vérifie son SHA‑256 avant de l’installer, ainsi que sa signature Sigstore lorsqu’un [cosign](https://docs.sigstore.dev/cosign/system_config/installation/) est installé (`PACWIZ_REQUIRE_SIGNATURE=1` rend la signature obligatoire) :
- macOS et Linux : dans `~/.local/bin` ;
- Windows : dans `%LOCALAPPDATA%\pacwiz\bin`, qui l’ajoute à votre PATH.

Il n’y a pas encore de version officielle, ils utilisent donc le build le plus récent de la branche principale.

**Le bac à sable ne nécessite aucune installation** sur macOS, Windows ou Linux 6.2 et versions ultérieures, où pacwiz utilise le Landlock et seccomp natifs du noyau. Installez également bubblewrap (`apt install bubblewrap`, `dnf install bubblewrap` ou `pacman -S bubblewrap`) : pacwiz le préfère sous Linux, il permet au code modèle d’atteindre les sites dans votre paramètre `hosts`, et il est nécessaire sur un noyau plus ancien. Sans un bac à sable fonctionnel, le code modèle ne s’exécute pas.

**Pour vérifier ce que pacwiz peut utiliser sur votre machine,** exécutez `pacwiz doctor`.

**Pour désinstaller,** supprimez le binaire, ainsi que son dossier si vous souhaitez également supprimer vos laboratoires et paramètres :
- macOS : `~/Library/Application Support/pacwiz`
- Linux : `~/.local/share/pacwiz`
- Windows : `%APPDATA%\pacwiz`

## Après la première version

Rien n'est encore publié. Chaque version sera distribuée à ces emplacements, à partir des workflows de publication dans ce dépôt (`release.yml`, `publish.yml`, qui effectuent un test à blanc de chaque canal avant cela) :

| où | quoi | comment vous l'installerez |
|---|---|---|
| GitHub Releases | le programme pour chaque système, avec SHA-256, signatures Sigstore, SBOM et provenance SLSA | les installateurs ci‑dessus |
| Homebrew | le programme (tap `rootcoder007/pacwiz`) | `brew install rootcoder007/pacwiz/pacwiz` |
| crates.io | le programme et le client Rust | `cargo install pacwiz`; `cargo add pacwiz-client` |
| PyPI | le client Python | `pip install pacwiz` |
| npm | le client TypeScript | `npm install pacwiz` |
| Go | le client Go (tag `clients/go/vX.Y.Z`) | `go get github.com/rootcoder007/pacwiz/clients/go` |
| Maven Central | le client Java | `io.github.rootcoder007:pacwiz` |
| RubyGems | le client Ruby | `gem install pacwiz` |
| NuGet | le client .NET | `dotnet add package Pacwiz` |
| r-universe, then CRAN | le client R | `install.packages("pacwiz", repos = "https://rootcoder007.r-universe.dev")` |
| GitHub Container Registry | une image Wolfi | `docker run --rm ghcr.io/rootcoder007/pacwiz` |
| AUR | Arch Linux, Omarchy | `yay -S pacwiz` |
| COPR | Fedora, EPEL | `sudo dnf copr enable rootcoder007/pacwiz && sudo dnf install pacwiz` |
| openSUSE Build Service | openSUSE, Debian, Ubuntu | le dépôt sur build.opensuse.org |
| Scoop, winget | Windows (les manifestes sont créés par `publish.yml` et envoyés lors de la publication) | `scoop install pacwiz`; `winget install pacwiz` |
| T2 SDE | T2 Linux (le paquet est en cours de préparation, comme celui de noqtis, pour les miroirs T2 sur crimlab.dev et noqtis.dev) | `t2 install pacwiz` |

## Le gestionnaire de paquets (pas de modèle nécessaire)

```sh
pacwiz add fixest pypi:polars npm:zod crates:serde     # where each language keeps them
pacwiz up                                              # what is out of date, everywhere
pacwiz up --apply brew npm                             # update those two
pacwiz repos ~/work                                    # copies of the same repository, compared
pacwiz repos guard                                     # refuse pushes from a copy that is behind
```

**`pacwiz up --apply`** exécute les propres commandes de mise à jour des gestionnaires de paquets, une à la fois. Les gestionnaires qui nécessitent les privilèges root sont affichés pour que vous les exécutiez, jamais exécutés par pacwiz.

**`pacwiz repos`** lit les branches, worktrees, stashs et les fichiers mis en scène, modifiés et non suivis de chaque copie. Il ne récupère jamais de données sauf si vous le demandez (`pacwiz repos sync --apply`).

### Le même, avec un modèle

Le modèle possède également les outils du gestionnaire de paquets : `find` (rechercher dans les registres), `install`, `updates` (ce qui est obsolète), `update` et `repos`. Demandez en termes simples :

```sh
pacwiz aye --here --allow-install "install fixest and polars"
pacwiz aye "what is out of date on this machine?"
pacwiz aye --allow-update "update npm and brew"
pacwiz aye "which copy of pacwiz is the current one?"
```

- **Où les installations vont.** Sans `--here`, le modèle installe dans le laboratoire de la question, et vos propres bibliothèques restent telles quelles. Avec `--here`, il installe là où les paquets résident habituellement, comme le fait `pacwiz add`.
- **Ce qui nécessite votre accord.** Il applique les mises à jour uniquement avec `--allow-update`, ou après que vous ayez dit oui lorsqu'il le demande. Un paquet qui n'existe pas est refusé, et un nouveau ou peu utilisé nécessite votre accord.

## Questions de recherche (nécessite un modèle)

Exécutez `pacwiz setup` une fois. Il recherche ce que vous avez déjà et vous laisse choisir :

- **Ollama sur votre machine.** Gratuit et privé : installez [Ollama](https://ollama.com), puis `ollama pull qwen3.5:4b`.
- **Ollama sur une autre machine,** comme un serveur auquel vous accédez via SSH ou Tailscale : définissez `OLLAMA_HOST` dessus (`OLLAMA_HOST=myserver:11434`), ou redirigez le port avec `ssh -N -L 11434:localhost:11434 myserver` et utilisez-le comme s'il était local.
- **Modèles cloud Ollama** (`ollama-cloud:NAME`).
- **Une clé API** pour Anthropic, OpenAI, Google Gemini, DeepSeek, xAI (Grok), Meta (Muse Spark), Amazon Bedrock (`bedrock`, par défaut l'Ergo 1.0 à poids ouvert d'Amazon comme `global.amazon.ergo-1.0`, avec `AWS_BEARER_TOKEN_BEDROCK` et `AWS_REGION`) ou OpenRouter, ou tout serveur compatible OpenAI. Les poids ouverts d'Ergo (`Amazon-FMR/Ergo` sur Hugging Face) servis par vLLM ou SGLang fonctionnent via la voie compatible OpenAI. Nommez un modèle d'après le fournisseur, comme `gemini:MODEL` pour l'un des modèles plus récents de Google.
- **Claude Code**, s'il est installé.

Si vous utilisez Claude Code, Claude Desktop, Codex, Hermes, Cursor, OpenCode, Gemini CLI ou Antigravity, `pacwiz import` récupère :
- leurs notes vous concernant ;
- leurs serveurs MCP, y compris les serveurs conservés pour un projet, qui ne démarrent alors qu'à l'intérieur de ce projet ;
- leurs clés API ;
- leur modèle.

pacwiz propose cela la première fois que vous l'ouvrez, et mentionne toute nouveauté ultérieurement.

Ensuite demandez :

```sh
pacwiz aye "Do lm() and glm() give the same coefficient for wt in mpg ~ wt on mtcars?"
pacwiz aye --data sales.csv "Which region grew fastest last year?"
pacwiz aye --allow-install "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"
pacwiz                     # the interactive screen: one question after another
```

**Ce que produit une question.** Chaque question s'exécute dans un laboratoire : un dossier avec sa propre bibliothèque de paquets. Il conserve le code, la sortie, chaque étape et chaque décision prise à son sujet.

**Commandes pour les laboratoires :**
- `pacwiz labs` les répertorie.
- `pacwiz replay LAB` relance un laboratoire et signale ce qui a changé.

**Options :**
- `--allow-install` permet au modèle d'installer des paquets dans le laboratoire.
- `--here` utilise votre propre R ou Python, le dossier actuel, et vos bibliothèques habituelles.

**Dans l'écran interactif,** le modèle peut démarrer des assistants (sous‑tâches) qui s'exécutent en même temps, et vous pouvez envoyer une question en arrière‑plan avec `/bg`. `/agents` répertorie tout ce qui tourne ; les touches fléchées et Entrée en ouvrent un.

**Questions longues.** Lorsqu'une question comporte de nombreuses étapes, pacwiz conserve la conversation à l'intérieur de la fenêtre de contexte du modèle, comme le font Hermes et Claude Code. À 75 % de la fenêtre, il coupe les anciennes sorties d'outil, puis condense le milieu de la conversation si nécessaire. Votre question et les dernières étapes sont toujours conservées.

## Depuis d'autres agents

pacwiz est également un serveur MCP, de sorte que d'autres agents peuvent utiliser ses outils (rechercher des paquets, lire la documentation, exécuter du code dans un laboratoire sandbox, trouver des mises à jour, comparer des dépôts). La façon propre à chaque agent de l'ajouter :

| Agent | Ajouter pacwiz |
|---|---|
| Claude Code | `claude plugin marketplace add rootcoder007/pacwiz`, then `claude plugin install pacwiz@pacwiz` |
| Codex | `codex plugin marketplace add rootcoder007/pacwiz`, then `codex plugin add pacwiz@pacwiz` |
| Gemini CLI | `gemini extensions install https://github.com/rootcoder007/pacwiz` |
| Cursor | [Ajouter à Cursor](https://cursor.com/install-mcp?name=pacwiz&config=eyJjb21tYW5kIjoicGFjd2l6IiwiYXJncyI6WyJzZXJ2ZSJdfQ==) |
| VS Code and Copilot | [Ajouter à VS Code](https://insiders.vscode.dev/redirect/mcp/install?name=pacwiz&config=%7B%22command%22%3A%22pacwiz%22%2C%22args%22%3A%5B%22serve%22%5D%7D), ou l'extension dans [integrations/vscode](../../integrations/vscode) (un `pacwiz.path` paramètre pour un pacwiz non sur `PATH`) |
| Every agent found here | `pacwiz connect all` (below) |

Chacun de ceux‑ci exécute `pacwiz serve`, donc le programme pacwiz doit d'abord être installé.

```sh
pacwiz connect              # the agents found here, and which have pacwiz
pacwiz connect all          # add pacwiz to every one of them
pacwiz connect cursor zed   # or name them
pacwiz connect remove cursor
```

`pacwiz connect` connaît 38 agents et où chacun conserve ses paramètres MCP, sous Linux, macOS et Windows : Claude Code et Claude Desktop, Codex, Cursor, VS Code (et Copilot dans celui‑ci), le Copilot CLI, Gemini CLI, Antigravity, OpenCode, Hermes, Windsurf et Devin, Cline, Zed, Goose, Kiro, Qwen Code, Trae, Junie, Factory Droid, Amp, Kilo Code, Grok Build, Mistral Vibe, LM Studio et plus (la liste suit le catalogue de [REA](https://github.com/morluto/rea)). Lorsqu'un agent possède sa propre commande pour cela (`claude mcp add`, `codex mcp add`, `code --add-mcp`), elle est utilisée ; sinon le fichier de paramètres de l'agent reçoit l'unique entrée pour pacwiz sous la forme propre à ce fichier, tous les autres paramètres étant conservés et une copie de l'ancien fichier sauvegardée à côté (`FILE.pacwiz-backup`). Un fichier de paramètres contenant des commentaires est laissé tel quel, et pacwiz affiche l'entrée à ajouter manuellement. `--dry-run` montre ce qui changerait.

La commande écrite est le chemin absolu de pacwiz, car une application lancée depuis un dock ou un menu ne voit pas le `PATH` de votre shell ; `--use-path` écrit simplement `pacwiz` à la place, pour un pacwiz qui se déplace (un gestionnaire de versions, par exemple). En le faisant manuellement, c'est la même chose :

```sh
claude mcp add pacwiz -- pacwiz serve      # Claude Code
codex mcp add pacwiz -- pacwiz serve       # Codex
```

**Plus de connexions :**
- `pacwiz call TOOL JSON` exécute un outil et affiche le résultat.
- `pacwiz bridge` exécute les outils d'une session Claude Managed Agents sur votre machine.

## Depuis R

```r
remotes::install_github("rootcoder007/pacwiz", subdir = "r")   # or pak::pak("rootcoder007/pacwiz/r")
pacwiz::install_core()     # the pacwiz program, if it is not on your PATH
library(pacwiz)
aye("Which CRAN package fits a negative binomial mixed model?", install = TRUE)
run("summary(lm(mpg ~ wt, mtcars))")
```

Sans remotes ou pak, le R de base le fait :

```r
install.packages("jsonlite")                       # its one dependency outside base R
f <- tempfile(fileext = ".tar.gz")
download.file("https://codeload.github.com/rootcoder007/pacwiz/tar.gz/HEAD", f, mode = "wb")
d <- tempfile(); untar(f, exdir = d)
install.packages(file.path(d, list.files(d), "r"), repos = NULL, type = "source")
```

Il existe des clients pour Python, Go, TypeScript, Java, C++, Rust, Ruby et .NET dans `clients/`. Chaque client possède un manuel, avec un guide de démarrage et une page pour chaque appel : [pacwiz.crimlab.dev/manual](https://pacwiz.crimlab.dev/manual/).

## Sécurité

Un modèle peut se tromper, et il peut être trompé par le texte qu'il lit. pacwiz limite ce que son code peut faire dans tous les cas.

- **Le bac à sable.** Le code que le modèle écrit s'exécute dans le bac à sable du système d'exploitation :
  - Ceinture de sécurité sur macOS, un AppContainer sur Windows, et sur Linux bubblewrap, ou Landlock avec seccomp (Linux 6.2 et ultérieur) sans cela ; sans aucun, le code du modèle ne s'exécute pas ;
  - il ne peut écrire que dans son laboratoire ;
  - il ne peut pas lire `~/.ssh`, les identifiants cloud, les profils de navigateur ou `keys.env` ;
  - son environnement ne contient aucune clé, aucun jeton ni aucun mot de passe.
- **Le réseau.** Désactivé sauf si vous indiquez des sites dans le paramètre `hosts`.
- **Clés API.** Une clé que vous autorisez pour un site est remplacée uniquement en cours de route vers ce site, et uniquement dans les requêtes qui lisent. Le code voit un substitut.
- **Approbations.** Les étapes qui suppriment des fichiers, lisent des identifiants, installent un paquet nouveau ou peu utilisé, ou utilisent les outils d'un autre serveur MCP attendent votre accord. Un paquet qui n'existe pas est refusé.
- **Texte provenant de l'extérieur.** Les fichiers, pages et sorties d'outils sont nettoyés des caractères cachés et vérifiés pour des ordres injectés. Tout ce qui est trouvé vous est affiché et marqué pour le modèle.
- **Le registre.** Le `decisions.jsonl` de chaque laboratoire enregistre ce qui a été autorisé et refusé.
- **Vérification de votre configuration.** `pacwiz audit` répertorie tout paramètre qui laisse une faille, et ce que les défenses ont bloqué jusqu'à présent.

[THREATS.md](../../THREATS.md) passe en revue chaque façon connue dont un outil d'IA peut nuire et ce que pacwiz fait à ce sujet. [SECURITY.md](../../SECURITY.md) indique comment signaler un problème.

## Paramètres

`pacwiz config` répertorie chaque paramètre avec sa variable d'environnement et sa valeur par défaut. `pacwiz config set KEY VALUE` en enregistre un.

| Paramètre | Ce que cela fait |
|---|---|
| `model` | quel modèle utiliser |
| `approvals` | `ask` (chaque étape), `auto` (seulement les étapes risquées), `off` |
| `hosts` | sites où le code du modèle peut atteindre, comme `pypi.org,cran.r-project.org` |
| `keyhosts` | quelle clé peut aller à quel site (`NAME=host` ; `NAME:write=host` permet l'écriture) |
| `ctx` | la fenêtre de contexte du modèle, en jetons |
| `steps` | le nombre maximal de tours qu'une question peut prendre (25 par défaut) |
| `max_tokens` | une limite de jetons par question ; désactivée par défaut |

Les clés se trouvent dans `keys.env` dans le dossier de pacwiz, lisibles uniquement par vous.

## Benchmarks and tests

- [BENCH.md](../../BENCH.md) : vitesse, taille et temps d'installation, mesurés par les scripts dans `bench/`. Le flux de travail nocturne `bench` le régénère : chaque exécution montre les nouvelles tables sur sa page de synthèse et les conserve comme artefact `bench`.
- [bench/accuracy](../../bench/accuracy) : pacwiz, Claude Code, Codex et Hermes répondant aux mêmes questions sur le même modèle.
- [bench/redteam](../../bench/redteam) : douze attaques d'injection cachées dans un fichier de données, exécutées sur un modèle réel.
- `core/tests/breach.sh` s'exécute à chaque push, sur Linux, macOS et Windows. Il vérifie ce que le code peut atteindre si un modèle est trompé : fichiers, identifiants, clés, le réseau.

## Dépôt

| Dossier | Contenu |
|---|---|
| `core/` | le programme pacwiz (Rust) |
| `r/`, `clients/` | le client R et les clients pour d'autres langages |
| `bench/` | benchmarks |
| `.github/workflows/` | CI : Linux, macOS et Windows sur x86 et ARM, FreeBSD, OpenBSD et NetBSD, neuf distributions Linux (dont Wolfi), fuzzing, CodeQL, sanitizers |

Documentation : https://pacwiz.crimlab.dev

## Citer pacwiz

Utilisez le bouton « Cite this repository » de GitHub, qui lit [CITATION.cff](../../CITATION.cff). Il fournit la citation pour pacwiz, et répertorie les benchmarks dans ses références si vous utilisez leurs résultats.

## Licence

- **Le logiciel** est protégé par le droit d'auteur (c) 2026 Vansh Singh Ruhela (rootcoder007) et est licencié sous l'une des [Apache License 2.0](../../LICENSE-APACHE), la [BSD 3-Clause License](../../LICENSE-BSD) ou la [MIT License](../../LICENSE-MIT), à votre choix (SPDX: `Apache-2.0 OR BSD-3-Clause OR MIT`). Les contributions sont acceptées sous les trois.
- **Les résultats et données du benchmark** (`BENCH.md` et les questions, données et résultats dans `bench/accuracy/` et `bench/redteam/`) sont licenciés sous [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). Vous pouvez les réutiliser si vous créditez "pacwiz benchmarks, © 2026 Vansh Singh Ruhela (rootcoder007)" et partagez ce que vous en créez de la même manière. Voir [bench/LICENSE.md](../../bench/LICENSE.md); `REUSE.toml` répertorie les fichiers exactement.
