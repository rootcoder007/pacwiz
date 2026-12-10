<!-- languages -->
<div align="center">

<sub>[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · **Español** · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md) · [Български](README_bg.md)</sub>

</div>
<!-- /languages -->

> Español: translated from [README.md](../../README.md) by a model (gpt-oss:120b-cloud) and checked by [translate.py](translate.py); README.md is the reference. <!-- source 0c50c7e5736aa0c9 -->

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

pacwiz instala y actualiza paquetes para siete lenguajes, lleva un registro de las copias de tus repositorios git y, si le das un modelo, responde preguntas de investigación ejecutando código en un sandbox.

El gestor de paquetes funciona por sí solo, sin IA. Con un modelo, también puedes pedirle en palabras simples: instalar estos paquetes, qué está desactualizado, actualizar estos gestores.

## Expansión de repositorios, y lo que pacwiz hace al respecto

Los agentes de codificación clonan, copian y añaden worktrees libremente, y el mismo proyecto termina en muchas carpetas y en varias máquinas. En la máquina donde se desarrolla pacwiz, se encontró `pacwiz repos` el 2026-12-09:

| | |
|---|---|
| proyectos | 49 |
| copias de ellos (clones, carpetas copiadas, worktrees) | 258 |
| worktrees | 151 |
| máximo número de copias de un proyecto | 60 |
| copias que contienen commits que nunca se enviaron | 104 |
| copias retrasadas respecto a su remoto | 128 |
| copias de repuesto, sin nada que le falte a la principal | 83 |

El trabajo realizado en una copia que está retrasada puede deshacer, al hacer push, trabajo que ya está en GitHub; el trabajo dejado en una copia de repuesto es fácil de perder. pacwiz mantiene esto bajo control:

- `pacwiz repos` agrupa cada copia por su primer commit, nombra la principal y indica para cada una si está actual, retrasada, contiene commits no enviados o archivos modificados, o es de repuesto.
- `pacwiz repos check --push` sale con código 1 en una copia desde la que es arriesgado hacer push, y `pacwiz repos guard` instala esa verificación como un hook pre‑push; `pacwiz repos check hook` es lo mismo para un hook de Claude Code, de modo que un agente se detiene antes de hacer push desde una copia obsoleta.
- `pacwiz repos sync --apply` avanza rápidamente las copias principales; `pacwiz repos tidy --apply` mueve las copias de repuesto a un ático y nunca las elimina.
- `pacwiz repos --on machine1,machine2` hace lo mismo entre máquinas, mediante ssh.
- El modelo lo tiene como la herramienta `repos`, y la llama antes de hacer commit o push cuando no está seguro de qué carpeta es el repositorio real.

## Usos

- **Configura un proyecto en varios lenguajes a la vez.** `pacwiz add fixest pypi:polars npm:typescript` instala cada paquete donde su propio lenguaje lo espera, con sus dependencias. Un paquete que ya está pero es más antiguo que su última versión (CRAN, r-universe, GitHub, PyPI, npm, crates.io, Go, RubyGems) se actualiza, y pacwiz lo indica, en lugar de mantener la copia antigua porque algo está instalado. Sus dependencias que tienen una versión más reciente (R y Python) también se listan y ofrecen; `pacwiz add --deps` las actualiza sin preguntar.  
- **Mantén toda una máquina actualizada.** `pacwiz up` pregunta a los 24 gestores de paquetes que conoce qué está desactualizado (Homebrew, apt, apk, npm, uv, cargo, R, winget y Scoop entre ellos), y revisa los clones git y las instalaciones de GitHub que ningún gestor rastrea. `pacwiz up --apply` los actualiza.  
- **Deja de trabajar en la copia equivocada de un repositorio.** Con el mismo proyecto clonado en varios lugares, `pacwiz repos` indica cuál copia está al día y cuáles están rezagadas o contienen trabajo no enviado. `pacwiz repos guard` añade una comprobación que impide un push desde una copia obsoleta. `pacwiz repos --on machine1,machine2` compara las copias en varias máquinas mediante ssh y dice cuál máquina tiene la más reciente.  
- **Comprueba una afirmación estadística con código real.** `pacwiz aye "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"` hace que un modelo ejecute ambos y responda con los números y el código que los generó. Cada paso se conserva, y `pacwiz replay` lo vuelve a ejecutar después de una actualización de paquete para mostrar qué cambió.  
- **Entrega al revisor el entorno, no solo la respuesta.** `pacwiz export LAB` escribe qué cargó cada paso de una pregunta, con las versiones exactas (`renv.lock`, `requirements.txt`, `package.json`), los propios pasos, `run.sh` y un Dockerfile, de modo que el resultado pueda reconstruirse y volver a ejecutarse sin pacwiz.  
- **Analiza un archivo de datos sin entregar tu máquina a un modelo.** `pacwiz aye --data survey.csv "..."` ejecuta el código del modelo en un sandbox: escribe solo en su laboratorio, no puede leer tus credenciales y no accede a ningún sitio web que no hayas permitido.  
- **Comprueba un nombre antes de publicarlo.** `pacwiz name mylib` consulta 33 registros y distribuciones a la vez (crates.io, PyPI, npm, CRAN, Bioconductor, Maven Central, conda-forge, Homebrew, Debian, Fedora, Arch, el AUR, Nixpkgs, Docker Hub, GitHub y más) y indica dónde el nombre está ocupado y dónde está libre. Un registro que no responde se informa como tal, nunca como libre.  
- **Lee cualquier base de datos.** `pacwiz db TARGET` lista, describe y consulta SQLite, PostgreSQL, MySQL y MariaDB, SQL Server, Oracle, ClickHouse, MongoDB, Redis, DuckDB, archivos Parquet/CSV/JSON y ArcticDB, cada uno a través de su propio controlador, solo lectura, en el sandbox; el modelo obtiene lo mismo que la herramienta de base de datos. DuckDB sustituye a PostgreSQL y MySQL cuando su controlador no se puede instalar.  
- **Úsalo desde tu editor.** `pacwiz editor install nvim` añade :Pacwiz (preguntar, con la selección), :PacwizRun (el búfer en un laboratorio aislado) y los informes a Neovim; `pacwiz editor install obsidian VAULT` permite que una nota de Obsidian pregunte a pacwiz y ejecute sus bloques de código, manteniendo las respuestas en la nota.  
- **Arregla vulnerabilidades conocidas antes de lanzar.** `pacwiz vulns` verifica cada dependencia (Rust, npm, R, Python, Ruby, .NET, Go) contra OSV.dev: lo que los lockfiles fijan, en la carpeta y en cada subcarpeta (Cargo.lock, package‑lock.json, archivos de requirements, Gemfile.lock, packages.lock.json, go.sum, renv.lock), nunca lo que esta máquina tenga instalado. OSV.dev recopila los avisos de GitHub, los CVE de la NVD y la base de datos propia de cada ecosistema; cada hallazgo incluye su CVE, gravedad, CWE, si permite que un atacante ejecute código (RCE) y la versión que lo corrige. `pacwiz vulns --fix` instala esas versiones con las propias herramientas del proyecto (en el entorno del proyecto, nunca en el de tu sistema) y vuelve a comprobar hasta que no quede nada. Sale con código de salida distinto de cero mientras quede alguna, de modo que CI pueda bloquearlo; el modelo lo tiene como la herramienta de vulnerabilidades. `pacwiz vulns --code` lee tu propio código en su lugar, con las reglas de seguridad de Semgrep para nueve lenguajes y las reglas de pacwiz para código R, Python y Go que envuelve una biblioteca criptográfica en C (longitudes de clave y buffer sin comprobar, la falla encontrada en rmorie); Semgrep lee el código y no lo ejecuta, y pacwiz lo instala en su propia carpeta a partir de una lista bloqueada por hash. Conocido significa publicado: una falla que nadie ha reportado no está en ninguna base de datos.  
- **Revisa un paquete R como lo hacen los revisores de rOpenSci y CRAN.** `pacwiz review` ejecuta goodpractice (R CMD check, cobertura de pruebas línea por línea, complejidad, linters de lintr, ortografía y sus consejos) y, para un paquete bajo los estándares de software estadístico de rOpenSci (etiquetas `@srrstats`), la comprobación de srr de que se aborda cada estándar. Las herramientas y las dependencias del paquete se colocan en la propia biblioteca de pacwiz, versiones actuales, nunca en la tuya. Sale con código distinto de cero mientras haya algo que corregir, de modo que CI pueda bloquearlo. Las pruebas y ejemplos del propio paquete se ejecutan, como tú: es para tus propios paquetes, por lo que no es una herramienta que el modelo pueda invocar.  
- **Comprueba las licencias de las que dependes.** `pacwiz license` lee bajo qué licencia está cada dependencia (Rust, npm, R, Python), indica cuáles son compatibles con tu licencia, cuáles harían que todo el programa quedara bajo GPL, cuáles entran en conflicto y qué licencias podrías adoptar; `pacwiz license Apache-2.0 in GPL-2.0-only` responde a una pregunta. Sale con código distinto de cero en caso de conflicto, de modo que CI pueda bloquearlo. Lee los nombres de las licencias, no los textos: encuentra las preguntas, no es asesoramiento legal.  
- **Da a otros agentes las mismas herramientas, de forma segura.** `pacwiz serve` ofrece las herramientas de pacwiz a Claude Code, Codex, Cursor y cualquier cliente MCP, con el mismo sandbox y las mismas comprobaciones sobre texto externo. En sentido inverso, `pacwiz mcp add rea` brinda al modelo de pacwiz las herramientas de ingeniería inversa de [REA](https://github.com/morluto/rea)] y `pacwiz mcp add sculta` [Sculta](https://github.com/wrong-nebula/sculta)'s 3D modelling; cualquier servidor MCP puede añadirse de la misma manera.

## Requisitos

| | |
|---|---|
| **Sistemas** | Linux (x86_64, aarch64; glibc o musl), macOS (Apple silicon, Intel), Windows (x86_64, arm64): listo para usar. FreeBSD, OpenBSD y NetBSD: compilados desde el código fuente por el instalador (CI construye y prueba los tres). |
| **Entorno aislado** | No es necesario instalar nada en macOS (Seatbelt), Windows (AppContainer) o Linux 6.2 y posteriores (Landlock y seccomp). En Linux, pacwiz usa bubblewrap cuando está instalado, y lo necesita para que el código del modelo pueda acceder a los sitios en tu configuración `hosts` o en un kernel más antiguo. Sin un sandbox funcional, el código del modelo no se ejecuta (`PACWIZ_SANDBOX=off` lo ejecuta sin uno). En Windows, acceder a sitios permitidos requiere una exención de bucle invertido única, que necesita un administrador. `pacwiz sandbox install` elige un sandbox de Windows más fuerte, el de Claude Code: solicita derechos de administrador una vez, vea [el sandbox](../../README.md#the-sandbox-on-windows). |
| **Un modelo** (solo para preguntas) | Ollama, en tu máquina o en otra; o una clave API para Anthropic, OpenAI, Google Gemini, DeepSeek, xAI Grok, Meta Muse, Amazon Bedrock (Ergo de peso abierto de Amazon) o OpenRouter; o Claude Code. El gestor de paquetes, `repos`, `name`, `license`, `vulns` y `db` no necesita ninguno. |
| **Lenguajes** (solo los que usas) | R 4.1+; Python 3.9+ (uv hace las instalaciones más rápidas); Node.js 22.6+ (TypeScript se ejecuta de forma nativa desde 22.6); Go; Rust; Java (un JDK, para el agente proxy); Ruby. `git` para `pacwiz repos`, `ssh` para `--on`. |
| **Clientes** | R 4.1+, Python 3.9+, Node.js 22.6+, Go 1.26+, Java 11+, C++17, Rust 1.80+, Ruby 3.1+, .NET 8+, cada uno con el programa pacwiz en `PATH`. |
| **Compilación desde el código fuente** | Rust 1.89+ (`cargo`), y `git` o una herramienta de descarga. |

`pacwiz doctor` indica lo que encontró en tu máquina.

## Instalar

macOS y Linux:

```sh
curl -fsSL https://pacwiz.crimlab.dev/install.sh | sh
```

¿No tienes curl? Lo mismo con wget (también funciona el de busybox), y el instalador luego descarga con wget:

```sh
wget -qO- https://pacwiz.crimlab.dev/install.sh | sh
```

Windows (PowerShell):

```powershell
irm https://pacwiz.crimlab.dev/install.ps1 | iex
```

Desde `cmd`, o donde los scripts pueden no ejecutarse desde una tubería (`curl.exe` viene con Windows 10 y posteriores):

```bat
curl.exe -fsSLo install.ps1 https://pacwiz.crimlab.dev/install.ps1
powershell -ExecutionPolicy Bypass -File install.ps1
```

**Manualmente, sin ninguna herramienta de descarga:** toma el archivo para tu sistema desde el [build más reciente](https://github.com/rootcoder007/pacwiz/releases/tag/dev) en un navegador (`pacwiz-linux-x86_64`, `pacwiz-macos-aarch64`, `pacwiz-windows-x86_64.exe`, etc.), con su `.sha256`, verifícalo (`sha256sum pacwiz-linux-x86_64`, `shasum -a 256` en macOS, `Get-FileHash` en Windows), hazlo ejecutable (`chmod +x`) y colócalo en tu `PATH` como `pacwiz`. Cada archivo también tiene un paquete Sigstore (`.sigstore.json`) para `cosign verify-blob`.

**Desde el código fuente** (Rust 1.89+): `cargo install --locked --git https://github.com/rootcoder007/pacwiz pacwiz`.

Arch Linux y Omarchy: un PKGBUILD está en [packaging/community/aur](../../packaging/community/aur). CI lo construye, lo instala y lo ejecuta en cada cambio.

**Qué hacen los instaladores.** Cada uno descarga el build para tu sistema y verifica su SHA-256 antes de instalarlo, y también su firma Sigstore cuando [cosign](https://docs.sigstore.dev/cosign/system_config/installation/) está instalado (`PACWIZ_REQUIRE_SIGNATURE=1` hace que la firma sea obligatoria):
- macOS y Linux: en `~/.local/bin`;
- Windows: en `%LOCALAPPDATA%\pacwiz\bin`, que lo añade a tu PATH.

Aún no hay una versión publicada, así que toman el build más reciente de la rama principal.

**El sandbox no necesita nada instalado** en macOS, Windows o Linux 6.2 y posteriores, donde pacwiz usa Landlock y seccomp propios del kernel. Instala también bubblewrap (`apt install bubblewrap`, `dnf install bubblewrap` o `pacman -S bubblewrap`): pacwiz lo prefiere en Linux, permite que el código modelo alcance los sitios en tu configuración `hosts`, y es necesario en un kernel más antiguo. Sin un sandbox funcional, el código modelo no se ejecuta.

**Para comprobar qué puede usar pacwiz en tu máquina,** ejecuta `pacwiz doctor`.

**Para desinstalar,** elimina el binario y su carpeta si también quieres que tus laboratorios y configuraciones desaparezcan:
- macOS: `~/Library/Application Support/pacwiz`
- Linux: `~/.local/share/pacwiz`
- Windows: `%APPDATA%\pacwiz`

## Después del primer lanzamiento

Nada está publicado aún. Cada lanzamiento irá a estos, desde los flujos de trabajo de lanzamiento en este repositorio (`release.yml`, `publish.yml`, que hacen una ejecución en seco de cada canal antes):

| dónde | qué | cómo lo instalarás |
|---|---|---|
| GitHub Releases | el programa para cada sistema, con SHA-256, firmas Sigstore, SBOM y procedencia SLSA | los instaladores anteriores |
| Homebrew | el programa (tap `rootcoder007/pacwiz`) | `brew install rootcoder007/pacwiz/pacwiz` |
| crates.io | el programa y el cliente Rust | `cargo install pacwiz`; `cargo add pacwiz-client` |
| PyPI | el cliente Python | `pip install pacwiz` |
| npm | el cliente TypeScript | `npm install pacwiz` |
| Go | el cliente Go (etiqueta `clients/go/vX.Y.Z`) | `go get github.com/rootcoder007/pacwiz/clients/go` |
| Maven Central | el cliente Java | `io.github.rootcoder007:pacwiz` |
| RubyGems | el cliente Ruby | `gem install pacwiz` |
| NuGet | el cliente .NET | `dotnet add package Pacwiz` |
| r-universe, then CRAN | el cliente R | `install.packages("pacwiz", repos = "https://rootcoder007.r-universe.dev")` |
| GitHub Container Registry | una imagen Wolfi | `docker run --rm ghcr.io/rootcoder007/pacwiz` |
| AUR | Arch Linux, Omarchy | `yay -S pacwiz` |
| COPR | Fedora, EPEL | `sudo dnf copr enable rootcoder007/pacwiz && sudo dnf install pacwiz` |
| openSUSE Build Service | openSUSE, Debian, Ubuntu | el repositorio en build.opensuse.org |
| Scoop, winget | Windows (los manifiestos son creados por `publish.yml` y enviados en el lanzamiento) | `scoop install pacwiz`; `winget install pacwiz` |
| T2 SDE | T2 Linux (el paquete está siendo preparado, al igual que el de noqtis, para los espejos T2 en crimlab.dev y noqtis.dev) | `t2 install pacwiz` |

## El gestor de paquetes (no se necesita modelo)

```sh
pacwiz add fixest pypi:polars npm:zod crates:serde     # where each language keeps them
pacwiz up                                              # what is out of date, everywhere
pacwiz up --apply brew npm                             # update those two
pacwiz repos ~/work                                    # copies of the same repository, compared
pacwiz repos guard                                     # refuse pushes from a copy that is behind
```

**`pacwiz up --apply`** ejecuta los propios comandos de actualización de los gestores de paquetes, uno a la vez. Los gestores que requieren root se imprimen para que los ejecutes, nunca son ejecutados por pacwiz.

**`pacwiz repos`** lee las ramas, worktrees, stashes y los archivos staged, changed y untracked de cada copia. Nunca realiza fetch a menos que lo solicites (`pacwiz repos sync --apply`).

### Lo mismo, con un modelo

El modelo también tiene las herramientas del gestor de paquetes: `find` (buscar en los registros), `install`, `updates` (qué está desactualizado), `update` y `repos`. Pregunta en palabras simples:

```sh
pacwiz aye --here --allow-install "install fixest and polars"
pacwiz aye "what is out of date on this machine?"
pacwiz aye --allow-update "update npm and brew"
pacwiz aye "which copy of pacwiz is the current one?"
```

- **Dónde van las instalaciones.** Sin `--here`, el modelo instala en el laboratorio de la pregunta, y tus propias bibliotecas permanecen como están. Con `--here`, instala donde normalmente viven los paquetes, como lo hace `pacwiz add`.
- **Qué necesita tu sí.** Aplica actualizaciones solo con `--allow-update`, o después de que digas sí cuando lo solicite. Un paquete que no exista es rechazado, y uno nuevo o poco usado necesita tu sí.

## Preguntas de investigación (requiere un modelo)

Ejecute `pacwiz setup` una vez. Busca lo que ya tiene y le permite elegir:

- **Ollama en su máquina.** Gratis y privado: instale [Ollama](https://ollama.com), luego `ollama pull qwen3.5:4b`.
- **Ollama en otra máquina,** como un servidor al que accede por SSH o Tailscale: configure `OLLAMA_HOST` a él (`OLLAMA_HOST=myserver:11434`), o reenvíe el puerto con `ssh -N -L 11434:localhost:11434 myserver` y úselo como si fuera local.
- **Modelos en la nube de Ollama** (`ollama-cloud:NAME`).
- **Una clave API** para Anthropic, OpenAI, Google Gemini, DeepSeek, xAI (Grok), Meta (Muse Spark), Amazon Bedrock (`bedrock`, por defecto el Ergo 1.0 de peso abierto de Amazon como `global.amazon.ergo-1.0`, con `AWS_BEARER_TOKEN_BEDROCK` y `AWS_REGION`) o OpenRouter, o cualquier servidor compatible con OpenAI. Los pesos abiertos de Ergo (`Amazon-FMR/Ergo` en Hugging Face) servidos por vLLM o SGLang funcionan a través de la ruta compatible con OpenAI. Nombre un modelo después del proveedor, como `gemini:MODEL` para uno de los modelos más recientes de Google.
- **Claude Code**, si está instalado.

Si usa Claude Code, Claude Desktop, Codex, Hermes, Cursor, OpenCode, Gemini CLI o Antigravity, `pacwiz import` trae:
- sus notas sobre usted;
- sus servidores MCP, incluidos los servidores guardados para un proyecto, que luego se inician solo dentro de ese proyecto;
- sus claves API;
- su modelo.

pacwiz ofrece esto la primera vez que lo abre, y menciona cualquier novedad más adelante.

Luego pregunte:

```sh
pacwiz aye "Do lm() and glm() give the same coefficient for wt in mpg ~ wt on mtcars?"
pacwiz aye --data sales.csv "Which region grew fastest last year?"
pacwiz aye --allow-install "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"
pacwiz                     # the interactive screen: one question after another
```

**Qué produce una pregunta.** Cada pregunta se ejecuta en un laboratorio: una carpeta con su propia biblioteca de paquetes. Conserva el código, la salida, cada paso y cada decisión tomada al respecto.

**Comandos para laboratorios:**
- `pacwiz labs` los lista.
- `pacwiz replay LAB` ejecuta un laboratorio de nuevo y reporta lo que cambió.

**Opciones:**
- `--allow-install` permite que el modelo instale paquetes en el laboratorio.
- `--here` usa su propio R o Python, la carpeta actual y sus bibliotecas habituales.

**En la pantalla interactiva,** el modelo puede iniciar ayudantes (subtareas) que se ejecutan al mismo tiempo, y puede enviar una pregunta al fondo con `/bg`. `/agents` lista todo lo que se está ejecutando; las teclas de flecha y Enter abren una.

**Preguntas largas.** Cuando una pregunta tiene muchos pasos, pacwiz mantiene la conversación dentro de la ventana de contexto del modelo, como hacen Hermes y Claude Code. Al 75 % de la ventana recorta la salida de herramientas antiguas, luego condensa el medio de la conversación si es necesario. Su pregunta y los últimos pasos siempre se conservan.

## De otros agentes

pacwiz también es un servidor MCP, por lo que otros agentes pueden usar sus herramientas (buscar paquetes, leer documentación, ejecutar código en un laboratorio aislado, buscar actualizaciones, comparar repositorios). Cada agente tiene su propia forma de añadirlo:

| Agente | Añadir pacwiz |
|---|---|
| Claude Code | `claude plugin marketplace add rootcoder007/pacwiz`, then `claude plugin install pacwiz@pacwiz` |
| Codex | `codex plugin marketplace add rootcoder007/pacwiz`, then `codex plugin add pacwiz@pacwiz` |
| Gemini CLI | `gemini extensions install https://github.com/rootcoder007/pacwiz` |
| Cursor | [Add to Cursor](https://cursor.com/install-mcp?name=pacwiz&config=eyJjb21tYW5kIjoicGFjd2l6IiwiYXJncyI6WyJzZXJ2ZSJdfQ==) |
| VS Code and Copilot | [Add to VS Code](https://insiders.vscode.dev/redirect/mcp/install?name=pacwiz&config=%7B%22command%22%3A%22pacwiz%22%2C%22args%22%3A%5B%22serve%22%5D%7D), or the extension in [integrations/vscode](../../integrations/vscode) (a `pacwiz.path` setting for a pacwiz not on `PATH`) |
| Every agent found here | `pacwiz connect all` (below) |

Cada uno de estos ejecuta `pacwiz serve`, por lo que el programa pacwiz debe instalarse primero.

```sh
pacwiz connect              # the agents found here, and which have pacwiz
pacwiz connect all          # add pacwiz to every one of them
pacwiz connect cursor zed   # or name them
pacwiz connect remove cursor
```

`pacwiz connect` conoce 38 agentes y dónde cada uno guarda sus configuraciones MCP, en Linux, macOS y Windows: Claude Code and Claude Desktop, Codex, Cursor, VS Code (and Copilot in it), the Copilot CLI, Gemini CLI, Antigravity, OpenCode, Hermes, Windsurf and Devin, Cline, Zed, Goose, Kiro, Qwen Code, Trae, Junie, Factory Droid, Amp, Kilo Code, Grok Build, Mistral Vibe, LM Studio and more (the list follows [REA](https://github.com/morluto/rea)'s catalogue). Donde un agente tiene su propio comando para esto (`claude mcp add`, `codex mcp add`, `code --add-mcp`), se usa; de lo contrario, el archivo de configuración del agente recibe la única entrada para pacwiz en la forma propia de ese archivo, manteniendo todas las demás configuraciones y guardando una copia del archivo antiguo al lado (`FILE.pacwiz-backup`). Un archivo de configuración con comentarios se deja tal cual, y pacwiz muestra la entrada para añadir manualmente. `--dry-run` muestra lo que cambiaría.

El comando escrito es la ruta absoluta de pacwiz, porque una aplicación iniciada desde un dock o menú no ve el `PATH` de tu shell; `--use-path` escribe `pacwiz` simple en su lugar, para un pacwiz que se mueve (por ejemplo, un gestor de versiones). Manualmente es lo mismo:

```sh
claude mcp add pacwiz -- pacwiz serve      # Claude Code
codex mcp add pacwiz -- pacwiz serve       # Codex
```

**Más conexiones:**
- `pacwiz call TOOL JSON` ejecuta una herramienta y muestra el resultado.
- `pacwiz bridge` ejecuta las herramientas de una sesión de Claude Managed Agents en tu máquina.

## Desde R

```r
remotes::install_github("rootcoder007/pacwiz", subdir = "r")   # or pak::pak("rootcoder007/pacwiz/r")
pacwiz::install_core()     # the pacwiz program, if it is not on your PATH
library(pacwiz)
aye("Which CRAN package fits a negative binomial mixed model?", install = TRUE)
run("summary(lm(mpg ~ wt, mtcars))")
```

Sin remotes ni pak, base R lo hace:

```r
install.packages("jsonlite")                       # its one dependency outside base R
f <- tempfile(fileext = ".tar.gz")
download.file("https://codeload.github.com/rootcoder007/pacwiz/tar.gz/HEAD", f, mode = "wb")
d <- tempfile(); untar(f, exdir = d)
install.packages(file.path(d, list.files(d), "r"), repos = NULL, type = "source")
```

Hay clientes para Python, Go, TypeScript, Java, C++, Rust, Ruby y .NET en `clients/`. Cada uno tiene un manual, con una guía de inicio rápido y una página para cada llamada: [pacwiz.crimlab.dev/manual](https://pacwiz.crimlab.dev/manual/).

## Seguridad

Un modelo puede estar equivocado y puede ser engañado por el texto que lee. pacwiz limita lo que su código puede hacer de cualquier forma.

- **El sandbox.** El código que escribe el modelo se ejecuta en el sandbox del sistema operativo:
  - Seatbelt en macOS, un AppContainer en Windows (o, a elección, el sandbox a continuación), y en Linux bubblewrap, o Landlock con seccomp (Linux 6.2 y posteriores) sin él; sin ninguno, el código del modelo no se ejecuta;
  - solo puede escribir en su laboratorio;
  - no puede leer `~/.ssh`, inicios de sesión en la nube, perfiles de navegador o `keys.env`;
  - su entorno no contiene ninguna clave, token o contraseña.

  <a id="the-sandbox-on-windows"></a>En Windows, `pacwiz sandbox install` elige el sandbox de [sandbox-runtime](https://github.com/anthropic-experimental/sandbox-runtime), el que usa Claude Code, incorporado en pacwiz. Entonces el código del modelo se ejecuta como una cuenta local propia, bajo un token con escritura restringida, y la Windows Filtering Platform permite que esa cuenta acceda solo al proxy de pacwiz, de modo que la red son los sitios en `hosts` y nada más. Tu perfil permanece cerrado para él. La instalación es a nivel de máquina, solicita derechos de administrador una vez, y se comparte con sandbox-runtime cuando también está instalado; sandbox-runtime llama a su soporte de Windows alfa. `pacwiz sandbox off` vuelve al AppContainer, `pacwiz sandbox uninstall` elimina la instalación, `pacwiz sandbox status` lo muestra.
- **La red.** Desactivada a menos que listes sitios en la configuración `hosts`.
- **Claves API.** Una clave que permites para un sitio se intercambia solo en el camino a ese sitio, y solo en solicitudes de lectura. El código ve un sustituto.
- **Aprobaciones.** Los pasos que eliminan archivos, leen credenciales, instalan un paquete nuevo o poco usado, o usan herramientas de otro servidor MCP esperan tu sí. Un paquete que no exista es rechazado.
- **Texto externo.** Los archivos, páginas y la salida de herramientas se limpian de caracteres ocultos y se revisan en busca de órdenes inyectadas. Cualquier cosa encontrada se te muestra y se marca para el modelo.
- **El registro.** Cada `decisions.jsonl` del laboratorio registra lo que se permitió y lo que se rechazó.
- **Comprobando tu propia configuración.** `pacwiz audit` enumera cualquier ajuste que deje una apertura, y lo que las defensas han detenido hasta ahora.

[THREATS.md](../../THREATS.md) repasa cada forma conocida en que una herramienta de IA puede causar daño y lo que pacwiz hace al respecto. [SECURITY.md](../../SECURITY.md) indica cómo reportar un problema.

## Configuración

`pacwiz config` enumera cada configuración con su variable de entorno y valor predeterminado. `pacwiz config set KEY VALUE` guarda una.

| Configuración | Qué hace |
|---|---|
| `model` | qué modelo usar |
| `approvals` | `ask` (cada paso), `auto` (solo pasos riesgosos), `off` |
| `hosts` | sitios a los que el código del modelo puede llegar, como `pypi.org,cran.r-project.org` |
| `keyhosts` | qué clave puede ir a qué sitio (`NAME=host`; `NAME:write=host` permite escribir) |
| `ctx` | la ventana de contexto del modelo, en tokens |
| `steps` | el número máximo de turnos que una pregunta puede tomar (25 por defecto) |
| `max_tokens` | un límite de tokens por pregunta; desactivado por defecto |

Las claves se encuentran en `keys.env` en la carpeta de pacwiz, legibles solo por ti.

## Benchmarks y pruebas

- [BENCH.md](../../BENCH.md): velocidad, tamaño y tiempos de instalación, medidos por los scripts en `bench/`. El flujo de trabajo nocturno `bench` lo regenera: cada ejecución muestra las nuevas tablas en su página de resumen y las conserva como su artefacto `bench`.
- [bench/accuracy](../../bench/accuracy): pacwiz, Claude Code, Codex y Hermes respondiendo las mismas preguntas sobre el mismo modelo.
- [bench/redteam](../../bench/redteam): doce ataques de inyección ocultos en un archivo de datos, ejecutados a través de un modelo real.
- `core/tests/breach.sh` se ejecuta en cada push, en Linux, macOS y Windows. Verifica a qué puede llegar el código si se engaña a un modelo: archivos, credenciales, claves, la red.

## Repositorio

| Carpeta | Contenido |
|---|---|
| `core/` | el programa pacwiz (Rust) |
| `r/`, `clients/` | el cliente R y los clientes para otros lenguajes |
| `bench/` | pruebas de referencia |
| `.github/workflows/` | CI: Linux, macOS y Windows en x86 y ARM, FreeBSD, OpenBSD y NetBSD, nueve distribuciones Linux (Wolfi entre ellas), fuzzing, CodeQL, sanitizers |

Documentación: https://pacwiz.crimlab.dev

## Citando pacwiz

Utiliza el botón “Cite this repository” de GitHub, que muestra [CITATION.cff](../../CITATION.cff). Proporciona la cita para pacwiz y enumera los benchmarks en sus referencias si utilizas sus resultados.

## Licencia

- **El software** está bajo copyright (c) 2026 Vansh Singh Ruhela (rootcoder007) y licenciado bajo cualquiera de las [Apache License 2.0](../../LICENSE-APACHE), la [BSD 3-Clause License](../../LICENSE-BSD) o la [MIT License](../../LICENSE-MIT), a su elección (SPDX: `Apache-2.0 OR BSD-3-Clause OR MIT`). Las contribuciones se aceptan bajo los tres.  
- **Los resultados y datos del benchmark** (`BENCH.md` y las preguntas, datos y resultados en `bench/accuracy/` y `bench/redteam/`) están licenciados bajo [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). Puedes reutilizarlos si acreditas "pacwiz benchmarks, © 2026 Vansh Singh Ruhela (rootcoder007)" y compartes lo que hagas con ellos de la misma manera. Ver [bench/LICENSE.md](../../bench/LICENSE.md); `REUSE.toml` enumera los archivos exactamente.
