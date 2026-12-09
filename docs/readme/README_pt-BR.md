<!-- languages -->
<div align="center">

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · **Português (Brasil)** · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md) · [Български](README_bg.md)

</div>
<!-- /languages -->

> Português (Brasil): translated from [README.md](../../README.md) by a model (gpt-oss:120b-cloud) and checked by [translate.py](translate.py); README.md is the reference. <!-- source 71c6a6acff60ee79 -->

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

pacwiz instala e atualiza pacotes para sete linguagens, acompanha as cópias dos seus repositórios git e, se você fornecer um modelo, responde a perguntas de pesquisa executando código em um sandbox.

O gerenciador de pacotes funciona por conta própria, sem IA. Com um modelo, você também pode solicitá‑lo em palavras simples: instalar esses pacotes, o que está desatualizado, atualizar esses gerenciadores.

## Expansão de repositórios e o que o pacwiz faz a respeito

Coding agents clonam, copiam e adicionam worktrees livremente, e o mesmo projeto acaba em muitas pastas e em várias máquinas. No laptop onde o pacwiz é desenvolvido, `pacwiz repos` encontrado, em 2026-12-09:

| | |
|---|---|
| projetos | 49 |
| cópias deles (clones, pastas copiadas, worktrees) | 258 |
| worktrees | 151 |
| o maior número de cópias de um projeto | 60 |
| cópias contendo commits que nunca foram enviados | 104 |
| cópias atrasadas em relação ao remoto | 128 |
| cópias excedentes, sem nada que a principal não tenha | 83 |

O trabalho feito em uma cópia que está atrasada pode desfazer, ao fazer push, trabalho já presente no GitHub; o trabalho deixado em uma cópia excedente é fácil de perder. O pacwiz mantém isso sob controle:

- `pacwiz repos` agrupa cada cópia pelo seu primeiro commit, nomeia a principal e indica para cada uma se está atual, atrasada, contém commits não enviados ou arquivos modificados, ou se é excedente.
- `pacwiz repos check --push` sai com código 1 em uma cópia da qual é arriscado fazer push, e `pacwiz repos guard` instala essa verificação como um hook pre‑push; `pacwiz repos check hook` faz o mesmo para um hook do Claude Code, de modo que um agente é interrompido antes de fazer push a partir de uma cópia obsoleta.
- `pacwiz repos sync --apply` avança rapidamente as cópias principais; `pacwiz repos tidy --apply` move cópias excedentes para um arquivo e nunca as exclui.
- `pacwiz repos --on laptop,server` faz o mesmo entre máquinas, via ssh.
- O modelo o tem como a ferramenta `repos` e a invoca antes de commitar ou fazer push quando não tem certeza de qual pasta é o repositório real.

## Usos

- **Configure um projeto em várias linguagens ao mesmo tempo.** `pacwiz add fixest pypi:polars npm:typescript` instala cada pacote onde sua própria linguagem o espera, com suas dependências.
- **Mantenha toda a máquina atualizada.** `pacwiz up` pergunta aos 24 gerenciadores de pacotes que conhece o que está desatualizado (Homebrew, apt, apk, npm, uv, cargo, R, winget e Scoop entre eles), e verifica os clones git e instalações do GitHub que nenhum gerenciador rastreia. `pacwiz up --apply` os atualiza.
- **Pare de trabalhar na cópia errada de um repositório.** Com o mesmo projeto clonado em vários locais, `pacwiz repos` indica qual cópia está atual e quais estão atrasadas ou contêm trabalho não enviado. `pacwiz repos guard` adiciona uma verificação que impede um push a partir de uma cópia obsoleta. `pacwiz repos --on laptop,server` compara as cópias em várias máquinas via ssh e indica qual máquina tem a mais recente.
- **Verifique uma afirmação estatística com código real.** `pacwiz aye "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"` tem um modelo que executa ambos e responde com os números e o código que os gerou. Cada passo é mantido, e `pacwiz replay` o executa novamente após uma atualização de pacote para mostrar o que mudou.
- **Forneça ao revisor o ambiente, não apenas a resposta.** `pacwiz export LAB` registra cada passo de uma pergunta carregado, nas versões exatas (`renv.lock`, `requirements.txt`, `package.json`), os próprios passos, `run.sh` e um Dockerfile, para que o resultado possa ser reconstruído e reexecutado sem pacwiz.
- **Analise um arquivo de dados sem entregar sua máquina a um modelo.** `pacwiz aye --data survey.csv "..."` executa o código do modelo em uma sandbox: ele grava apenas em seu laboratório, não pode ler suas credenciais e não acessa nenhum site que você não tenha permitido.
- **Verifique um nome antes de publicar.** `pacwiz name mylib` consulta 33 registros e distribuições de uma vez (crates.io, PyPI, npm, CRAN, Bioconductor, Maven Central, conda-forge, Homebrew, Debian, Fedora, Arch, o AUR, Nixpkgs, Docker Hub, GitHub e mais) e indica onde o nome está ocupado e onde está livre. Um registro que não responde é relatado como tal, nunca como livre.
- **Leia qualquer banco de dados.** `pacwiz db TARGET` lista, descreve e consulta SQLite, PostgreSQL, MySQL e MariaDB, SQL Server, Oracle, ClickHouse, MongoDB, Redis, DuckDB, arquivos Parquet/CSV/JSON e ArcticDB, cada um através de seu próprio driver, somente leitura, na sandbox; o modelo obtém o mesmo que a ferramenta de banco de dados. DuckDB substitui PostgreSQL e MySQL onde seus drivers não podem ser instalados.
- **Use-o a partir do seu editor.** `pacwiz editor install nvim` adiciona :Pacwiz (perguntar, com a seleção), :PacwizRun (o buffer em um laboratório sandbox) e os relatórios ao Neovim; `pacwiz editor install obsidian VAULT` permite que uma nota do Obsidian pergunte ao pacwiz e execute seus blocos de código, mantendo as respostas na nota.
- **Corrija vulnerabilidades conhecidas antes de lançar.** `pacwiz vulns` verifica cada dependência (Rust, npm, R, Python, Go) contra o OSV.dev, que reúne avisos do GitHub, as CVEs da NVD e o banco de dados próprio de cada ecossistema, e relata cada uma com sua CVE, gravidade, CWE, se permite que um atacante execute código (RCE) e a versão que a corrige. `pacwiz vulns --fix` instala essas versões com as próprias ferramentas do projeto (no ambiente do projeto, nunca no seu sistema) e verifica novamente até que nada reste. Ele sai com código diferente de zero enquanto houver alguma, permitindo que o CI bloqueie; o modelo o tem como a ferramenta vulns. Conhecido significa publicado: uma falha que ninguém reportou não está em nenhum banco de dados.
- **Verifique as licenças das quais você depende.** `pacwiz license` lê sob qual licença cada dependência está (Rust, npm, R, Python), indica quais são compatíveis com sua licença, quais trariam todo o programa sob a GPL, quais entram em conflito e quais licenças você poderia adotar; `pacwiz license Apache-2.0 in GPL-2.0-only` responde a uma pergunta. Ele sai com código diferente de zero em caso de conflito, permitindo que o CI bloqueie. Ele lê nomes de licenças, não os textos: ele identifica as questões, não constitui aconselhamento jurídico.
- **Forneça a outros agentes as mesmas ferramentas, com segurança.** `pacwiz serve` oferece as ferramentas do pacwiz ao Claude Code, Codex, Cursor e qualquer cliente MCP, com a mesma sandbox e as mesmas verificações em texto externo.

## Instalação

macOS e Linux:

```sh
curl -fsSL https://pacwiz.crimlab.dev/install.sh | sh
```

Windows (PowerShell):

```powershell
irm https://pacwiz.crimlab.dev/install.ps1 | iex
```

Arch Linux e Omarchy: um PKGBUILD está em [packaging/community/aur](../../packaging/community/aur). CI o compila, instala e executa a cada mudança, e ele vai para o AUR com o primeiro lançamento (`yay -S pacwiz` depois).

**O que os instaladores fazem.** Cada um baixa a compilação para o seu sistema e verifica seu SHA-256 antes de instalá‑la:
- macOS e Linux: em `~/.local/bin`;
- Windows: em `%LOCALAPPDATA%\pacwiz\bin`, que ele adiciona ao seu PATH.

Ainda não há lançamento, então eles usam a compilação mais recente da branch principal.

**O sandbox não precisa de nada instalado** no macOS, Windows ou Linux 5.13 ou superior. No Linux, pacwiz usa o Landlock e seccomp nativos do kernel. Instale também o bubblewrap (`apt install bubblewrap`, `dnf install bubblewrap` ou `pacman -S bubblewrap`) se o código do modelo precisar alcançar os sites na sua configuração `hosts`, ou se o seu kernel for mais antigo.

**Para verificar o que o pacwiz pode usar na sua máquina,** execute `pacwiz doctor`.

**Para desinstalar,** delete o binário e sua pasta se quiser que seus laboratórios e configurações também sejam removidos:
- macOS: `~/Library/Application Support/pacwiz`
- Linux: `~/.local/share/pacwiz`
- Windows: `%APPDATA%\pacwiz`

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

- **Onde as instalações vão.** Sem `--here`, o modelo instala no laboratório da pergunta, e suas próprias bibliotecas permanecem como estão. Com `--here`, ele instala onde os pacotes normalmente ficam, como `pacwiz add` faz.
- **O que precisa da sua confirmação.** Ele aplica atualizações somente com `--allow-update`, ou depois que você disser sim quando ele perguntar. Um pacote que não existe é recusado, e um novo ou pouco usado precisa da sua confirmação.

## Perguntas de pesquisa (necessita de um modelo)

Execute `pacwiz setup` uma vez. Ele procura o que você já tem e permite que você escolha:

- **Ollama na sua máquina.** Gratuito e privado: instale [Ollama](https://ollama.com), então `ollama pull qwen3.5:4b`.
- **Ollama em outra máquina,** como um servidor que você acessa via SSH ou Tailscale: configure `OLLAMA_HOST` para ele (`OLLAMA_HOST=myserver:11434`), ou encaminhe a porta com `ssh -N -L 11434:localhost:11434 myserver` e use como se fosse local.
- **Modelos de nuvem Ollama** (`ollama-cloud:NAME`).
- **Uma chave de API** para Anthropic, OpenAI, Google Gemini, DeepSeek, xAI (Grok), Meta (Muse Spark) ou OpenRouter, ou qualquer servidor compatível com OpenAI. Nomeie um modelo após o provedor, como `gemini:MODEL` para um dos modelos mais recentes do Google.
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

**O que uma pergunta produz.** Cada pergunta é executada em um laboratório: uma pasta com sua própria biblioteca de pacotes. Ele mantém o código, a saída, cada passo e cada decisão tomada sobre ele.

**Comandos para laboratórios:**
- `pacwiz labs` lista‑os.
- `pacwiz replay LAB` executa um laboratório novamente e relata o que mudou.

**Opções:**
- `--allow-install` permite que o modelo instale pacotes no laboratório.
- `--here` usa seu próprio R ou Python, a pasta atual e suas bibliotecas habituais.

**Na tela interativa,** o modelo pode iniciar auxiliares (subtarefas) que rodam ao mesmo tempo, e você pode enviar uma pergunta para o plano de fundo com `/bg`. `/agents` lista tudo que está em execução; as teclas de seta e Enter abrem um.

**Perguntas longas.** Quando uma pergunta tem muitas etapas, pacwiz mantém a conversa dentro da janela de contexto do modelo, como fazem Hermes e Claude Code. Aos 75 % da janela ele recorta a saída antiga de ferramentas, depois condensa o meio da conversa se necessário. Sua pergunta e as etapas mais recentes são sempre mantidas.

## De outros agentes

pacwiz também é um servidor MCP, então outros agentes podem usar suas ferramentas (buscar pacotes, ler documentação, executar código em um laboratório sandbox, encontrar atualizações, comparar repositórios):

```sh
claude mcp add pacwiz -- pacwiz serve      # Claude Code
codex mcp add pacwiz -- pacwiz serve       # Codex
```

**Mais conexões:**
- `pacwiz call TOOL JSON` executa uma ferramenta e imprime o resultado.
- `pacwiz bridge` executa as ferramentas de uma sessão Claude Managed Agents na sua máquina.

## From R

```r
remotes::install_github("rootcoder007/pacwiz", subdir = "r")
pacwiz::install_core()     # the pacwiz program, if it is not on your PATH
library(pacwiz)
aye("Which CRAN package fits a negative binomial mixed model?", install = TRUE)
run("summary(lm(mpg ~ wt, mtcars))")
```

Existem clientes para Python, Go, TypeScript, Java, C++ e Rust em `clients/`. Cada um tem um manual, com um guia de início rápido e uma página para cada chamada: [pacwiz.crimlab.dev/manual](https://pacwiz.crimlab.dev/manual/).

## Segurança

Um modelo pode estar errado e pode ser enganado pelo texto que lê. pacwiz limita o que seu código pode fazer de qualquer forma.

- **A sandbox.** O código que o modelo escreve é executado na sandbox do sistema operacional:
  - Seatbelt no macOS, um AppContainer no Windows e, no Linux, Landlock com seccomp (bubblewrap quando o código pode alcançar sites permitidos, ou o kernel for mais antigo que 5.13);
  - ele pode gravar apenas em seu laboratório;
  - ele não pode ler `~/.ssh`, logins de nuvem, perfis de navegador ou `keys.env`;
  - seu ambiente não contém nenhuma chave, token ou senha.
- **The network.** Desligada a menos que você liste sites na configuração `hosts`.
- **API keys.** Uma chave que você permite para um site é inserida apenas no caminho para esse site, e somente em requisições que leem. O código vê um substituto.
- **Approvals.** Etapas que excluem arquivos, leem credenciais, instalam um pacote novo ou pouco usado, ou utilizam ferramentas de outro servidor MCP aguardam sua confirmação. Um pacote que não existe é recusado.
- **Text from outside.** Arquivos, páginas e saídas de ferramentas são limpos de caracteres ocultos e verificados quanto a instruções injetadas. Qualquer coisa encontrada é mostrada a você e marcada para o modelo.
- **The record.** O `decisions.jsonl` de cada laboratório registra o que foi permitido e recusado.
- **Checking your own setup.** `pacwiz audit` lista qualquer configuração que deixe uma brecha, e o que as defesas já impediram até agora.

[THREATS.md](../../THREATS.md) percorre cada forma conhecida de uma ferramenta de IA causar dano e o que o pacwiz faz a respeito. [SECURITY.md](../../SECURITY.md) explica como relatar um problema.

## Configurações

`pacwiz config` lista todas as configurações com sua variável de ambiente e padrão. `pacwiz config set KEY VALUE` salva uma.

| Configuração | O que faz |
|---|---|
| `model` | qual modelo usar |
| `approvals` | `ask` (cada passo), `auto` (apenas passos arriscados), `off` |
| `hosts` | sites onde o código do modelo pode chegar, como `pypi.org,cran.r-project.org` |
| `keyhosts` | qual tecla pode ir para qual site (`NAME=host`; `NAME:write=host` permite que escreva) |
| `ctx` | a janela de contexto do modelo, em tokens |
| `steps` | o número máximo de turnos que uma pergunta pode levar (25 por padrão) |
| `max_tokens` | um limite de tokens por pergunta; desativado por padrão |

As chaves ficam em `keys.env` na pasta do pacwiz, legíveis apenas por você.

## Benchmarks e testes

- [BENCH.md](../../BENCH.md): velocidade, tamanho e tempos de instalação, medidos pelos scripts em `bench/` e atualizados após cada push para a branch principal.
- [bench/accuracy](../../bench/accuracy): pacwiz, Claude Code, Codex e Hermes respondendo às mesmas perguntas no mesmo modelo.
- [bench/redteam](../../bench/redteam): doze ataques de injeção ocultos em um arquivo de dados, executados em um modelo real.
- `core/tests/breach.sh` roda em cada push, no Linux, macOS e Windows. Ele verifica o que o código pode alcançar se um modelo for enganado: arquivos, credenciais, chaves, a rede.

## Repositório

| Pasta | Conteúdo |
|---|---|
| `core/` | o programa pacwiz (Rust) |
| `r/`, `clients/` | o cliente R e os clientes para outras linguagens |
| `bench/` | benchmark |
| `.github/workflows/` | CI: Linux, macOS e Windows em x86 e ARM, FreeBSD, OpenBSD e NetBSD, nove distribuições Linux (incluindo Wolfi), fuzzing, CodeQL, sanitizadores |

Documentação: https://pacwiz.crimlab.dev

## Citando pacwiz

Use o botão “Cite this repository” do GitHub, que lê [CITATION.cff](../../CITATION.cff). Ele fornece a citação para o pacwiz e lista os benchmarks nas suas referências se você usar os resultados deles.

## Licença

- **O software** tem copyright (c) 2026 Vansh Singh Ruhela (rootcoder007) e está licenciado sob qualquer uma das [Apache License 2.0](../../LICENSE-APACHE), a [BSD 3-Clause License](../../LICENSE-BSD) ou a [MIT License](../../LICENSE-MIT), a seu critério (SPDX: `Apache-2.0 OR BSD-3-Clause OR MIT`). Contribuições são aceitas sob as três.
- **Os resultados e dados de benchmark** (`BENCH.md` e as perguntas, dados e resultados em `bench/accuracy/` e `bench/redteam/`) são licenciados sob [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). Você pode reutilizá‑los se creditar "pacwiz benchmarks, © 2026 Vansh Singh Ruhela (rootcoder007)" e compartilhar o que criar a partir deles de forma semelhante. Veja [bench/LICENSE.md](../../bench/LICENSE.md); `REUSE.toml` lista os arquivos exatamente.
