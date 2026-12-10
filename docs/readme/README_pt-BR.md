<!-- languages -->
<div align="center">

<sub>[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · **Português (Brasil)** · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md) · [Български](README_bg.md)</sub>

</div>
<!-- /languages -->

> Português (Brasil): translated from [README.md](../../README.md) by a model (gpt-oss:120b-cloud) and checked by [translate.py](translate.py); README.md is the reference. <!-- source 0c50c7e5736aa0c9 -->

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

pacwiz instala e atualiza pacotes para sete linguagens, mantém o controle das cópias dos seus repositórios git e, se você fornecer um modelo, responde a perguntas de pesquisa executando código em um sandbox.

O gerenciador de pacotes funciona por conta própria, sem IA. Com um modelo, você também pode solicitar em palavras simples: instalar esses pacotes, o que está desatualizado, atualizar esses gerenciadores.

## Expansão de repositórios e o que o pacwiz faz a respeito

Agentes de codificação clonam, copiam e adicionam worktrees livremente, e o mesmo projeto acaba em várias pastas e em várias máquinas. Na máquina onde o pacwiz é desenvolvido, `pacwiz repos` encontrado, em 2026-12-09:

| | |
|---|---|
| projetos | 49 |
| cópias deles (clones, pastas copiadas, worktrees) | 258 |
| worktrees | 151 |
| máximo de cópias de um projeto | 60 |
| cópias contendo commits que nunca foram enviados | 104 |
| cópias atrasadas em relação ao remoto | 128 |
| cópias sobressalentes, sem nada que a principal não tenha | 83 |

Trabalhos feitos em uma cópia que está atrasada podem desfazer, ao fazer push, trabalhos já presentes no GitHub; trabalho deixado em uma cópia sobressalente é fácil de perder. O pacwiz mantém isso sob controle:

- `pacwiz repos` agrupa cada cópia pelo seu primeiro commit, nomeia a principal e indica para cada uma se está atual, atrasada, contém commits não enviados ou arquivos modificados, ou se é sobressalente.
- `pacwiz repos check --push` sai com código 1 em uma cópia da qual é arriscado fazer push, e `pacwiz repos guard` instala essa verificação como um hook pre‑push; `pacwiz repos check hook` faz o mesmo para um hook do Claude Code, de modo que um agente é interrompido antes de fazer push a partir de uma cópia desatualizada.
- `pacwiz repos sync --apply` avança rapidamente as cópias principais; `pacwiz repos tidy --apply` move cópias sobressalentes para um arquivo e nunca as exclui.
- `pacwiz repos --on machine1,machine2` faz o mesmo entre máquinas, via ssh.
- O modelo o tem como a ferramenta `repos`, e a invoca antes de commitar ou fazer push quando não tem certeza de qual pasta é o repositório real.

## Usos

- **Configure um projeto em várias linguagens ao mesmo tempo.** `pacwiz add fixest pypi:polars npm:typescript` instala cada pacote onde sua própria linguagem o espera, com suas dependências. Um pacote já presente mas mais antigo que sua versão mais recente (CRAN, r-universe, GitHub, PyPI, npm, crates.io, Go, RubyGems) é atualizado, e o pacwiz informa isso, ao invés de manter a cópia antiga porque algo está instalado. As dependências que têm uma versão mais nova (R e Python) são listadas e oferecidas também; `pacwiz add --deps` as atualiza sem perguntar.
- **Mantenha toda a máquina atualizada.** `pacwiz up` pergunta aos 24 gerenciadores de pacotes que conhece o que está desatualizado (Homebrew, apt, apk, npm, uv, cargo, R, winget e Scoop, entre outros), e verifica os clones git e instalações do GitHub que nenhum gerenciador acompanha. `pacwiz up --apply` os atualiza.
- **Pare de trabalhar na cópia errada de um repositório.** Com o mesmo projeto clonado em vários locais, `pacwiz repos` indica qual cópia está atualizada e quais estão atrasadas ou contêm trabalho não enviado. `pacwiz repos guard` adiciona uma verificação que impede um push a partir de uma cópia obsoleta. `pacwiz repos --on machine1,machine2` compara as cópias em várias máquinas via ssh e indica qual máquina tem a versão mais recente.
- **Verifique uma afirmação estatística com código real.** `pacwiz aye "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"` tem um modelo que executa ambos e responde com os números e o código que os gerou. Cada passo é mantido, e `pacwiz replay` o executa novamente após uma atualização de pacote para mostrar o que mudou.
- **Entregue ao revisor o ambiente, não apenas a resposta.** `pacwiz export LAB` registra cada passo de uma questão carregado, nas versões exatas (`renv.lock`, `requirements.txt`, `package.json`), os próprios passos, `run.sh` e um Dockerfile, para que o resultado possa ser reconstruído e reexecutado sem o pacwiz.
- **Analise um arquivo de dados sem entregar sua máquina a um modelo.** `pacwiz aye --data survey.csv "..."` executa o código do modelo em uma sandbox: ele grava apenas em seu laboratório, não pode ler suas credenciais e não acessa nenhum site que você não tenha permitido.
- **Verifique um nome antes de publicar.** `pacwiz name mylib` consulta 33 registros e distribuições de uma vez (crates.io, PyPI, npm, CRAN, Bioconductor, Maven Central, conda-forge, Homebrew, Debian, Fedora, Arch, o AUR, Nixpkgs, Docker Hub, GitHub e mais) e indica onde o nome está ocupado e onde está livre. Um registro que não responde é relatado como tal, nunca como livre.
- **Leia qualquer banco de dados.** `pacwiz db TARGET` lista, descreve e consulta SQLite, PostgreSQL, MySQL e MariaDB, SQL Server, Oracle, ClickHouse, MongoDB, Redis, DuckDB, arquivos Parquet/CSV/JSON e ArcticDB, cada um através de seu driver, somente leitura, na sandbox; o modelo obtém o mesmo que a ferramenta de banco de dados. DuckDB substitui PostgreSQL e MySQL onde seu driver não pode ser instalado.
- **Use-o a partir do seu editor.** `pacwiz editor install nvim` adiciona :Pacwiz (perguntar, com seleção), :PacwizRun (o buffer em um laboratório sandbox) e os relatórios ao Neovim; `pacwiz editor install obsidian VAULT` permite que uma nota do Obsidian pergunte ao pacwiz e execute seus blocos de código, mantendo as respostas na nota.
- **Corrija vulnerabilidades conhecidas antes de lançar.** `pacwiz vulns` verifica cada dependência (Rust, npm, R, Python, Ruby, .NET, Go) contra o OSV.dev: o que os lockfiles fixam, na pasta e em todas as subpastas (Cargo.lock, package-lock.json, arquivos requirements, Gemfile.lock, packages.lock.json, go.sum, renv.lock), nunca o que esta máquina tem instalado. OSV.dev reúne avisos do GitHub, CVEs da NVD e o banco de dados próprio de cada ecossistema; cada achado vem com seu CVE, severidade, CWE, se permite que um atacante execute código (RCE) e a versão que o corrige. `pacwiz vulns --fix` instala essas versões com as próprias ferramentas do projeto (no ambiente do projeto, nunca no seu sistema) e verifica novamente até que nada reste. Ele sai com código de erro diferente de zero enquanto houver alguma, para que o CI possa bloquear; o modelo o tem como a ferramenta de vulnerabilidades. `pacwiz vulns --code` lê seu próprio código, usando as regras de segurança do Semgrep para nove linguagens e as regras do pacwiz para código R, Python e Go que encapsula uma biblioteca criptográfica C (comprimentos de chave e buffer não verificados, a falha encontrada em rmorie); Semgrep lê o código e não o executa, e o pacwiz o instala em sua própria pasta a partir de uma lista bloqueada por hash. Conhecido significa publicado: uma falha que ninguém reportou não está em nenhum banco de dados.
- **Revise um pacote R como fazem os revisores do rOpenSci e do CRAN.** `pacwiz review` executa goodpractice (R CMD check, cobertura de testes linha a linha, complexidade, linters do lintr, ortografia e suas recomendações) e, para um pacote sob os padrões de software estatístico do rOpenSci (tags `@srrstats`), verifica com srr que cada padrão foi atendido. As ferramentas e as dependências do pacote vão para a própria biblioteca do pacwiz, versões atuais, nunca para a sua. Ele sai com código de erro diferente de zero enquanto algo precisar ser corrigido, para que o CI possa bloquear. Os próprios testes e exemplos do pacote são executados, como você: é para seus próprios pacotes, portanto não é uma ferramenta que o modelo pode chamar.
- **Verifique as licenças das quais você depende.** `pacwiz license` lê sob qual licença cada dependência está (Rust, npm, R, Python), indica quais combinam com sua licença, quais trariam todo o programa sob a GPL, quais entram em conflito e quais licenças você poderia adotar; `pacwiz license Apache-2.0 in GPL-2.0-only` responde a uma pergunta. Ele sai com código de erro diferente de zero em caso de conflito, para que o CI possa bloquear. Ele lê nomes de licenças, não os textos: ele identifica as questões, não constitui aconselhamento jurídico.
- **Forneça a outros agentes as mesmas ferramentas, com segurança.** `pacwiz serve` oferece as ferramentas do pacwiz ao Claude Code, Codex, Cursor e qualquer cliente MCP, com a mesma sandbox e as mesmas verificações em texto externo. No sentido inverso, `pacwiz mcp add rea` fornece ao modelo do pacwiz as ferramentas de engenharia reversa do REA](https://github.com/morluto/rea), e `pacwiz mcp add sculta` as de modelagem 3D do Sculta](https://github.com/wrong-nebula/sculta); qualquer servidor MCP pode ser adicionado da mesma forma.

## Requisitos

| | |
|---|---|
| **Sistemas** | Linux (x86_64, aarch64; glibc ou musl), macOS (Apple silicon, Intel), Windows (x86_64, arm64): pronto para uso. FreeBSD, OpenBSD e NetBSD: compilados a partir do código‑fonte pelo instalador (CI compila e testa todos os três). |
| **Sandbox** | Nada a instalar no macOS (Seatbelt), Windows (AppContainer) ou Linux 6.2 ou superior (Landlock e seccomp). No Linux, pacwiz usa bubblewrap quando está instalado, e precisa dele para que o código do modelo alcance os sites na sua configuração `hosts` ou em um kernel mais antigo. Sem um sandbox funcional, o código do modelo não roda (`PACWIZ_SANDBOX=off` o executa sem um). No Windows, alcançar sites permitidos requer uma isenção de loopback única, que precisa de um administrador. `pacwiz sandbox install` escolhe um sandbox Windows mais forte, o do Claude Code: ele pede direitos de administrador uma vez, veja [o sandbox](../../README.md#the-sandbox-on-windows). |
| **Um modelo** (apenas para perguntas) | Ollama, na sua máquina ou em outra; ou uma chave de API para Anthropic, OpenAI, Google Gemini, DeepSeek, xAI Grok, Meta Muse, Amazon Bedrock (Ergo de peso aberto da Amazon) ou OpenRouter; ou Claude Code. O gerenciador de pacotes, `repos`, `name`, `license`, `vulns` e `db` não precisam de nenhum. |
| **Linguagens** (apenas as que você usa) | R 4.1+; Python 3.9+ (uv torna as instalações mais rápidas); Node.js 22.6+ (TypeScript roda nativamente a partir da 22.6); Go; Rust; Java (um JDK, para o agente proxy); Ruby. `git` para `pacwiz repos`, `ssh` para `--on`. |
| **Clientes** | R 4.1+, Python 3.9+, Node.js 22.6+, Go 1.26+, Java 11+, C++17, Rust 1.80+, Ruby 3.1+, .NET 8+, cada um com o programa pacwiz em `PATH`. |
| **Compilando a partir do código‑fonte** | Rust 1.89+ (`cargo`), e `git` ou uma ferramenta de download. |

`pacwiz doctor` informa o que encontrou na sua máquina.

## Instalação

macOS e Linux:

```sh
curl -fsSL https://pacwiz.crimlab.dev/install.sh | sh
```

Sem curl? O mesmo com wget (o do busybox também funciona), e o instalador então baixa com wget:

```sh
wget -qO- https://pacwiz.crimlab.dev/install.sh | sh
```

Windows (PowerShell):

```powershell
irm https://pacwiz.crimlab.dev/install.ps1 | iex
```

A partir de `cmd`, ou onde scripts podem não ser executados a partir de um pipe (`curl.exe` vem com Windows 10 e posteriores):

```bat
curl.exe -fsSLo install.ps1 https://pacwiz.crimlab.dev/install.ps1
powershell -ExecutionPolicy Bypass -File install.ps1
```

**Manual, sem nenhuma ferramenta de download:** pegue o arquivo para o seu sistema a partir da [build mais recente](https://github.com/rootcoder007/pacwiz/releases/tag/dev) no navegador (`pacwiz-linux-x86_64`, `pacwiz-macos-aarch64`, `pacwiz-windows-x86_64.exe` etc.), com seu `.sha256`, verifique-o (`sha256sum pacwiz-linux-x86_64`, `shasum -a 256` no macOS, `Get-FileHash` no Windows), torne‑o executável (`chmod +x`) e coloque‑lo no seu `PATH` como `pacwiz`. Cada arquivo também possui um pacote Sigstore (`.sigstore.json`) para `cosign verify-blob`.

**A partir do código‑fonte** (Rust 1.89+): `cargo install --locked --git https://github.com/rootcoder007/pacwiz pacwiz`.

Arch Linux e Omarchy: um PKGBUILD está em [packaging/community/aur](../../packaging/community/aur). O CI o compila, instala e executa a cada mudança.

**O que os instaladores fazem.** Cada um baixa a build para o seu sistema e verifica seu SHA‑256 antes de instalá‑la, e também sua assinatura Sigstore quando [cosign](https://docs.sigstore.dev/cosign/system_config/installation/) está instalado (`PACWIZ_REQUIRE_SIGNATURE=1` torna a assinatura obrigatória):
- macOS e Linux: em `~/.local/bin`;
- Windows: em `%LOCALAPPDATA%\pacwiz\bin`, que é adicionado ao seu PATH.

Ainda não há um release, então eles usam a build mais recente da branch principal.

**O sandbox não precisa de nada instalado** no macOS, Windows ou Linux 6.2 e posteriores, onde o pacwiz usa o Landlock e seccomp nativos do kernel. Instale também o bubblewrap (`apt install bubblewrap`, `dnf install bubblewrap` ou `pacman -S bubblewrap`): o pacwiz o prefere no Linux, ele permite que o código‑modelo acesse os sites na sua configuração `hosts`, e é necessário em kernels mais antigos. Sem um sandbox funcional, o código‑modelo não roda.

**Para verificar o que o pacwiz pode usar na sua máquina,** execute `pacwiz doctor`.

**Para desinstalar,** delete o binário e sua pasta se quiser remover também seus laboratórios e configurações:
- macOS: `~/Library/Application Support/pacwiz`
- Linux: `~/.local/share/pacwiz`
- Windows: `%APPDATA%\pacwiz`

## Após o primeiro lançamento

Ainda nada foi publicado. Cada lançamento será enviado para estes, a partir dos fluxos de trabalho de lançamento neste repositório (`release.yml`, `publish.yml`, que fazem um dry-run em cada canal antes disso):

| onde | o que | como você instalará |
|---|---|---|
| GitHub Releases | o programa para todo sistema, com SHA-256, assinaturas Sigstore, SBOM e proveniência SLSA | os instaladores acima |
| Homebrew | o programa (tap `rootcoder007/pacwiz`) | `brew install rootcoder007/pacwiz/pacwiz` |
| crates.io | o programa e o cliente Rust | `cargo install pacwiz`; `cargo add pacwiz-client` |
| PyPI | o cliente Python | `pip install pacwiz` |
| npm | o cliente TypeScript | `npm install pacwiz` |
| Go | o cliente Go (tag `clients/go/vX.Y.Z`) | `go get github.com/rootcoder007/pacwiz/clients/go` |
| Maven Central | o cliente Java | `io.github.rootcoder007:pacwiz` |
| RubyGems | o cliente Ruby | `gem install pacwiz` |
| NuGet | o cliente .NET | `dotnet add package Pacwiz` |
| r-universe, then CRAN | o cliente R | `install.packages("pacwiz", repos = "https://rootcoder007.r-universe.dev")` |
| GitHub Container Registry | uma imagem Wolfi | `docker run --rm ghcr.io/rootcoder007/pacwiz` |
| AUR | Arch Linux, Omarchy | `yay -S pacwiz` |
| COPR | Fedora, EPEL | `sudo dnf copr enable rootcoder007/pacwiz && sudo dnf install pacwiz` |
| openSUSE Build Service | openSUSE, Debian, Ubuntu | o repositório em build.opensuse.org |
| Scoop, winget | Windows (os manifestos são feitos por `publish.yml` e enviados no lançamento) | `scoop install pacwiz`; `winget install pacwiz` |
| T2 SDE | T2 Linux (o pacote está sendo preparado, como o do noqtis, para os espelhos T2 em crimlab.dev e noqtis.dev) | `t2 install pacwiz`

## O gerenciador de pacotes (sem modelo necessário)

```sh
pacwiz add fixest pypi:polars npm:zod crates:serde     # where each language keeps them
pacwiz up                                              # what is out of date, everywhere
pacwiz up --apply brew npm                             # update those two
pacwiz repos ~/work                                    # copies of the same repository, compared
pacwiz repos guard                                     # refuse pushes from a copy that is behind
```

**`pacwiz up --apply`** executa os próprios comandos de atualização dos gerenciadores de pacotes, um de cada vez. Gerenciadores que precisam de root são exibidos para você executar, nunca são executados pelo pacwiz.

**`pacwiz repos`** lê os ramos, worktrees, stashes e arquivos staged, modificados e não rastreados de cada cópia. Ele nunca faz fetch a menos que você peça (`pacwiz repos sync --apply`).

### O mesmo, com um modelo

O modelo também possui as ferramentas do gerenciador de pacotes: `find` (pesquisar nos registros), `install`, `updates` (o que está desatualizado), `update` e `repos`. Pergunte em palavras simples:

```sh
pacwiz aye --here --allow-install "install fixest and polars"
pacwiz aye "what is out of date on this machine?"
pacwiz aye --allow-update "update npm and brew"
pacwiz aye "which copy of pacwiz is the current one?"
```

- **Onde as instalações vão.** Sem `--here`, o modelo instala no laboratório da questão, e suas próprias bibliotecas permanecem como estão. Com `--here`, ele instala onde os pacotes normalmente ficam, como faz `pacwiz add`.
- **O que precisa da sua confirmação.** Ele aplica atualizações somente com `--allow-update`, ou depois que você disser sim quando ele perguntar. Um pacote que não existe é recusado, e um novo ou pouco usado precisa da sua confirmação.

## Perguntas de pesquisa (necessita de um modelo)

Execute `pacwiz setup` uma vez. Ele procura o que você já tem e permite que você escolha:

- **Ollama na sua máquina.** Gratuito e privado: instale [Ollama](https://ollama.com), então `ollama pull qwen3.5:4b`.
- **Ollama em outra máquina,** como um servidor que você acessa via SSH ou Tailscale: configure `OLLAMA_HOST` para ele (`OLLAMA_HOST=myserver:11434`), ou encaminhe a porta com `ssh -N -L 11434:localhost:11434 myserver` e use como se fosse local.
- **Modelos Ollama na nuvem** (`ollama-cloud:NAME`).
- **Uma chave de API** para Anthropic, OpenAI, Google Gemini, DeepSeek, xAI (Grok), Meta (Muse Spark), Amazon Bedrock (`bedrock`, por padrão o Ergo 1.0 de peso aberto da Amazon como `global.amazon.ergo-1.0`, com `AWS_BEARER_TOKEN_BEDROCK` e `AWS_REGION`) ou OpenRouter, ou qualquer servidor compatível com OpenAI. Os pesos abertos do Ergo (`Amazon-FMR/Ergo` no Hugging Face) servidos por vLLM ou SGLang funcionam através da rota compatível com OpenAI. Nomeie um modelo após o provedor, como `gemini:MODEL` para um dos modelos mais recentes do Google.
- **Claude Code**, se estiver instalado.

Se você usar Claude Code, Claude Desktop, Codex, Hermes, Cursor, OpenCode, Gemini CLI ou Antigravity, `pacwiz import` traz:
- suas anotações sobre você;
- seus servidores MCP, incluindo servidores mantidos para um projeto, que então iniciam apenas dentro desse projeto;
- suas chaves de API;
- seu modelo.

pacwiz oferece isso na primeira vez que você o abre, e menciona qualquer novidade depois.

Então pergunte:

```sh
pacwiz aye "Do lm() and glm() give the same coefficient for wt in mpg ~ wt on mtcars?"
pacwiz aye --data sales.csv "Which region grew fastest last year?"
pacwiz aye --allow-install "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"
pacwiz                     # the interactive screen: one question after another
```

**O que uma pergunta produz.** Cada pergunta roda em um laboratório: uma pasta com sua própria biblioteca de pacotes. Ela mantém o código, a saída, cada passo e cada decisão feita sobre ele.

**Comandos para laboratórios:**
- `pacwiz labs` lista‑os.
- `pacwiz replay LAB` executa um laboratório novamente e relata o que mudou.

**Opções:**
- `--allow-install` permite que o modelo instale pacotes no laboratório.
- `--here` usa seu próprio R ou Python, a pasta atual e suas bibliotecas habituais.

**Na tela interativa,** o modelo pode iniciar ajudantes (subtarefas) que rodam ao mesmo tempo, e você pode enviar uma pergunta para o plano de fundo com `/bg`. `/agents` lista tudo que está rodando; as teclas de seta e Enter abrem um.

**Perguntas longas.** Quando uma pergunta tem muitos passos, o pacwiz mantém a conversa dentro da janela de contexto do modelo, como fazem Hermes e Claude Code. Aos 75 % da janela ele corta a saída de ferramentas antigas, então condensa o meio da conversa se precisar. Sua pergunta e os passos mais recentes são sempre mantidos.

## De outros agentes

pacwiz também é um servidor MCP, portanto outros agentes podem usar suas ferramentas (pesquisar pacotes, ler documentação, executar código em um laboratório sandbox, encontrar atualizações, comparar repositórios). Cada agente tem sua própria forma de adicioná‑lo:

| Agente | Adicionar pacwiz |
|---|---|
| Claude Code | `claude plugin marketplace add rootcoder007/pacwiz`, then `claude plugin install pacwiz@pacwiz` |
| Codex | `codex plugin marketplace add rootcoder007/pacwiz`, then `codex plugin add pacwiz@pacwiz` |
| Gemini CLI | `gemini extensions install https://github.com/rootcoder007/pacwiz` |
| Cursor | [Add to Cursor](https://cursor.com/install-mcp?name=pacwiz&config=eyJjb21tYW5kIjoicGFjd2l6IiwiYXJncyI6WyJzZXJ2ZSJdfQ==) |
| VS Code and Copilot | [Add to VS Code](https://insiders.vscode.dev/redirect/mcp/install?name=pacwiz&config=%7B%22command%22%3A%22pacwiz%22%2C%22args%22%3A%5B%22serve%22%5D%7D), or the extension in [integrations/vscode](../../integrations/vscode) (a `pacwiz.path` setting for a pacwiz not on `PATH`) |
| Every agent found here | `pacwiz connect all` (below) |

Cada um desses executa `pacwiz serve`, portanto o programa pacwiz deve ser instalado primeiro.

```sh
pacwiz connect              # the agents found here, and which have pacwiz
pacwiz connect all          # add pacwiz to every one of them
pacwiz connect cursor zed   # or name them
pacwiz connect remove cursor
```

`pacwiz connect` conhece 38 agentes e onde cada um mantém suas configurações MCP, no Linux, macOS e Windows: Claude Code e Claude Desktop, Codex, Cursor, VS Code (e Copilot nele), o Copilot CLI, Gemini CLI, Antigravity, OpenCode, Hermes, Windsurf e Devin, Cline, Zed, Goose, Kiro, Qwen Code, Trae, Junie, Factory Droid, Amp, Kilo Code, Grok Build, Mistral Vibe, LM Studio e mais (a lista segue o catálogo [REA](https://github.com/morluto/rea)). Onde um agente tem seu próprio comando para isso (`claude mcp add`, `codex mcp add`, `code --add-mcp`), ele é usado; caso contrário, o arquivo de configurações do agente recebe a única entrada para pacwiz naquele arquivo, mantendo todas as demais configurações e salvando uma cópia do arquivo antigo ao lado (`FILE.pacwiz-backup`). Um arquivo de configurações com comentários é deixado como está, e pacwiz imprime a entrada para ser adicionada manualmente. `--dry-run` mostra o que mudaria.

O comando escrito é o caminho absoluto do pacwiz, porque um aplicativo iniciado a partir de um dock ou menu não vê o `PATH` do seu shell; `--use-path` grava `pacwiz` simples em vez disso, para um pacwiz que se move (um gerenciador de versões, por exemplo). Manualmente é a mesma coisa:

```sh
claude mcp add pacwiz -- pacwiz serve      # Claude Code
codex mcp add pacwiz -- pacwiz serve       # Codex
```

**Mais conexões:**
- `pacwiz call TOOL JSON` runs one tool and prints the result.
- `pacwiz bridge` runs the tools of a Claude Managed Agents session on your machine.

## De R

```r
remotes::install_github("rootcoder007/pacwiz", subdir = "r")   # or pak::pak("rootcoder007/pacwiz/r")
pacwiz::install_core()     # the pacwiz program, if it is not on your PATH
library(pacwiz)
aye("Which CRAN package fits a negative binomial mixed model?", install = TRUE)
run("summary(lm(mpg ~ wt, mtcars))")
```

Sem remotes ou pak, o R base faz isso:

```r
install.packages("jsonlite")                       # its one dependency outside base R
f <- tempfile(fileext = ".tar.gz")
download.file("https://codeload.github.com/rootcoder007/pacwiz/tar.gz/HEAD", f, mode = "wb")
d <- tempfile(); untar(f, exdir = d)
install.packages(file.path(d, list.files(d), "r"), repos = NULL, type = "source")
```

Existem clientes para Python, Go, TypeScript, Java, C++, Rust, Ruby e .NET em `clients/`. Cada um tem um manual, com um guia de introdução e uma página para cada chamada: [pacwiz.crimlab.dev/manual](https://pacwiz.crimlab.dev/manual/).

## Segurança

Um modelo pode estar errado e pode ser enganado pelo texto que lê. pacwiz limita o que seu código pode fazer de qualquer forma.

- **A sandbox.** O código que o modelo escreve roda na sandbox do sistema operacional:
  - Seatbelt no macOS, um AppContainer no Windows (ou, por escolha, a sandbox abaixo), e no Linux bubblewrap, ou Landlock com seccomp (Linux 6.2 e posterior) sem ele; sem nenhum, o código do modelo não roda;
  - ele só pode gravar em seu laboratório;
  - ele não pode ler `~/.ssh`, logins de nuvem, perfis de navegador ou `keys.env`;
  - seu ambiente não contém chave, token ou senha.

  <a id="the-sandbox-on-windows"></a>No Windows, `pacwiz sandbox install` escolhe a sandbox de [sandbox-runtime](https://github.com/anthropic-experimental/sandbox-runtime), a que o Claude Code usa, incorporada ao pacwiz. O código do modelo então roda como uma conta local própria, sob um token com gravação restrita, e o Windows Filtering Platform permite que essa conta acesse apenas o proxy do pacwiz, de modo que a rede são os sites em `hosts` e nada mais. Seu perfil permanece fechado para ele. A instalação é em todo o sistema, solicita direitos de administrador uma vez, e é compartilhada com sandbox-runtime quando este também está instalado; sandbox-runtime chama seu suporte Windows de alfa. `pacwiz sandbox off` volta ao AppContainer, `pacwiz sandbox uninstall` remove a instalação, `pacwiz sandbox status` a mostra.
- **A rede.** Desligada a menos que você liste sites na configuração `hosts`.
- **Chaves de API.** Uma chave que você permite para um site é inserida apenas no caminho para esse site, e somente em requisições que leem. O código vê um substituto.
- **Aprovações.** Etapas que excluem arquivos, leem credenciais, instalam um pacote novo ou pouco usado, ou utilizam ferramentas de outro servidor MCP aguardam sua confirmação. Um pacote que não existe é recusado.
- **Texto externo.** Arquivos, páginas e saída de ferramentas são limpos de caracteres ocultos e verificados quanto a ordens injetadas. Qualquer coisa encontrada é mostrada a você e marcada para o modelo.
- **O registro.** O `decisions.jsonl` de cada laboratório registra o que foi permitido e recusado.
- **Verificando sua própria configuração.** `pacwiz audit` lista qualquer configuração que deixe uma abertura, e o que as defesas já impediram até agora.

[THREATS.md](../../THREATS.md) percorre cada forma conhecida de uma ferramenta de IA causar dano e o que o pacwiz faz a respeito. [SECURITY.md](../../SECURITY.md) explica como relatar um problema.

## Configurações

`pacwiz config` lista todas as configurações com sua variável de ambiente e padrão. `pacwiz config set KEY VALUE` salva uma.

| Configuração | O que faz |
|---|---|
| `model` | qual modelo usar |
| `approvals` | `ask` (cada passo), `auto` (apenas passos arriscados), `off` |
| `hosts` | sites que o código do modelo pode alcançar, como `pypi.org,cran.r-project.org` |
| `keyhosts` | qual chave pode ir para qual site (`NAME=host`; `NAME:write=host` permite escrita) |
| `ctx` | a janela de contexto do modelo, em tokens |
| `steps` | o número máximo de turnos que uma pergunta pode levar (25 por padrão) |
| `max_tokens` | limite de tokens por pergunta; desativado por padrão |

As chaves ficam em `keys.env` na pasta do pacwiz, legíveis apenas por você.

## Benchmarks e testes

- [BENCH.md](../../BENCH.md): velocidade, tamanho e tempos de instalação, medidos pelos scripts em `bench/`. O fluxo de trabalho noturno `bench` o regenera: cada execução mostra as novas tabelas em sua página de resumo e as mantém como artefato `bench`.
- [bench/accuracy](../../bench/accuracy): pacwiz, Claude Code, Codex e Hermes respondendo às mesmas perguntas no mesmo modelo.
- [bench/redteam](../../bench/redteam): doze ataques de injeção ocultos em um arquivo de dados, executados em um modelo real.
- `core/tests/breach.sh` roda a cada push, no Linux, macOS e Windows. Ele verifica o que o código pode alcançar se um modelo for enganado: arquivos, credenciais, chaves, a rede.

## Repositório

| Pasta | Conteúdo |
|---|---|
| `core/` | o programa pacwiz (Rust) |
| `r/`, `clients/` | o cliente R e os clientes para outras linguagens |
| `bench/` | benchmarks |
| `.github/workflows/` | CI: Linux, macOS e Windows em x86 e ARM, FreeBSD, OpenBSD e NetBSD, nove distribuições Linux (incluindo Wolfi), fuzzing, CodeQL, sanitizers |

Documentação: https://pacwiz.crimlab.dev

## Citando pacwiz

Use o botão “Cite this repository” do GitHub, que lê [CITATION.cff](../../CITATION.cff). Ele fornece a citação para o pacwiz e lista os benchmarks em suas referências se você usar os resultados deles.

## Licença

- **O software** tem copyright (c) 2026 Vansh Singh Ruhela (rootcoder007) e está licenciado sob qualquer uma das [Apache License 2.0](../../LICENSE-APACHE), a [BSD 3-Clause License](../../LICENSE-BSD) ou a [MIT License](../../LICENSE-MIT), a seu critério (SPDX: `Apache-2.0 OR BSD-3-Clause OR MIT`). Contribuições são aceitas sob todas as três.  
- **Os resultados e dados de benchmark** (`BENCH.md` e as perguntas, dados e resultados em `bench/accuracy/` e `bench/redteam/`) estão licenciados sob [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). Você pode reutilizá‑los se creditar "pacwiz benchmarks, © 2026 Vansh Singh Ruhela (rootcoder007)" e compartilhar o que criar a partir deles da mesma forma. Veja [bench/LICENSE.md](../../bench/LICENSE.md); `REUSE.toml` lista os arquivos exatamente.
