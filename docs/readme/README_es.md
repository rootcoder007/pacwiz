<!-- languages -->
<div align="center">

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · **Español** · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md) · [Български](README_bg.md)

</div>
<!-- /languages -->

> Español: translated from [README.md](../../README.md) by a model (gpt-oss:120b-cloud) and checked by [translate.py](translate.py); README.md is the reference. <!-- source 71c6a6acff60ee79 -->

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

pacwiz instala y actualiza paquetes para siete lenguajes, lleva un registro de las copias de tus repositorios git y, si le das un modelo, responde preguntas de investigación ejecutando código en un sandbox.

El gestor de paquetes funciona por sí solo, sin IA. Con un modelo, también puedes pedirlo en palabras simples: instalar estos paquetes, qué está desactualizado, actualizar estos gestores.

## Expansión del repositorio, y lo que pacwiz hace al respecto

Los agentes de codificación clonan, copian y añaden worktrees libremente, y el mismo proyecto termina en muchas carpetas y en varios equipos. En el portátil donde se desarrolla pacwiz, se encontró `pacwiz repos` el 2026-12-09:

| | |
|---|---|
| proyectos | 49 |
| copias de ellos (clones, carpetas copiadas, worktrees) | 258 |
| worktrees | 151 |
| el mayor número de copias de un proyecto | 60 |
| copias que contienen commits que nunca se enviaron | 104 |
| copias retrasadas respecto a su remoto | 128 |
| copias de repuesto, sin nada que le falte a la principal | 83 |

- `pacwiz repos` agrupa cada copia por su primer commit, nombra la principal y dice para cada una si está actual, retrasada, contiene commits no enviados o archivos modificados, o es de repuesto.  
- `pacwiz repos check --push` sale con código 1 en una copia desde la que es arriesgado hacer push, y `pacwiz repos guard` instala esa verificación como un hook pre‑push; `pacwiz repos check hook` es lo mismo para un hook de Claude Code, de modo que un agente se detiene antes de hacer push desde una copia obsoleta.  
- `pacwiz repos sync --apply` avanza rápidamente las copias principales; `pacwiz repos tidy --apply` mueve las copias de repuesto a un ático y nunca las elimina.  
- `pacwiz repos --on laptop,server` hace lo mismo entre máquinas, a través de ssh.  
- El modelo lo tiene como la herramienta `repos`, y la llama antes de hacer commit o push cuando no está seguro de cuál carpeta es el repositorio real.

## Usos

- **Configura un proyecto en varios lenguajes a la vez.** `pacwiz add fixest pypi:polars npm:typescript` instala cada paquete donde su propio lenguaje lo espera, con sus dependencias.
- **Mantén toda una máquina actualizada.** `pacwiz up` pregunta a los 24 gestores de paquetes que conoce qué está desactualizado (Homebrew, apt, apk, npm, uv, cargo, R, winget y Scoop entre ellos), y verifica los clones git y las instalaciones de GitHub que ningún gestor rastrea. `pacwiz up --apply` los actualiza.
- **Deja de trabajar en la copia equivocada de un repositorio.** Con el mismo proyecto clonado en varios lugares, `pacwiz repos` indica qué copia está actualizada y cuáles están atrasadas o contienen trabajo no enviado. `pacwiz repos guard` añade una comprobación que impide un push desde una copia obsoleta. `pacwiz repos --on laptop,server` compara las copias en varias máquinas mediante ssh y dice cuál máquina tiene la más reciente.
- **Verifica una afirmación estadística con código real.** `pacwiz aye "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"` hace que un modelo lo ejecute y responda con los números y el código que los produjo. Cada paso se conserva, y `pacwiz replay` lo vuelve a ejecutar después de una actualización de paquetes para mostrar qué cambió.
- **Entrega al revisor el entorno, no solo la respuesta.** `pacwiz export LAB` escribe qué cargó cada paso de una pregunta, en las versiones exactas (`renv.lock`, `requirements.txt`, `package.json`), los propios pasos, `run.sh` y un Dockerfile, de modo que el resultado pueda reconstruirse y volver a ejecutarse sin pacwiz.
- **Analiza un archivo de datos sin entregar tu máquina a un modelo.** `pacwiz aye --data survey.csv "..."` ejecuta el código del modelo en un sandbox: escribe solo en su laboratorio, no puede leer tus credenciales y no accede a ningún sitio web que no hayas permitido.
- **Comprueba un nombre antes de publicarlo.** `pacwiz name mylib` consulta 33 registros y distribuciones a la vez (crates.io, PyPI, npm, CRAN, Bioconductor, Maven Central, conda-forge, Homebrew, Debian, Fedora, Arch, el AUR, Nixpkgs, Docker Hub, GitHub y más) y dice dónde el nombre está ocupado y dónde está libre. Un registro que no responde se informa como tal, nunca como libre.
- **Lee cualquier base de datos.** `pacwiz db TARGET` lista, describe y consulta SQLite, PostgreSQL, MySQL y MariaDB, SQL Server, Oracle, ClickHouse, MongoDB, Redis, DuckDB, archivos Parquet/CSV/JSON y ArcticDB, cada uno a través de su propio controlador, solo lectura, en el sandbox; el modelo obtiene lo mismo que la herramienta de base de datos. DuckDB sustituye a PostgreSQL y MySQL donde su controlador no se puede instalar.
- **Úsalo desde tu editor.** `pacwiz editor install nvim` añade :Pacwiz (preguntar, con la selección), :PacwizRun (el búfer en un laboratorio aislado) y los informes a Neovim; `pacwiz editor install obsidian VAULT` permite que una nota de Obsidian pregunte a pacwiz y ejecute sus bloques de código, manteniendo las respuestas en la nota.
- **Corrige vulnerabilidades conocidas antes de lanzar.** `pacwiz vulns` verifica cada dependencia (Rust, npm, R, Python, Go) contra OSV.dev, que recopila los avisos de GitHub, los CVE de NVD y la propia base de datos de cada ecosistema, y reporta cada una con su CVE, gravedad, CWE, si permite a un atacante ejecutar código (RCE) y la versión que la corrige. `pacwiz vulns --fix` instala esas versiones con las propias herramientas del proyecto (en el entorno del proyecto, nunca en el de tu sistema) y vuelve a comprobar hasta que no quede nada. Sale con código distinto de cero mientras quede alguna, de modo que CI pueda bloquearla; el modelo la tiene como la herramienta de vulnerabilidades. Conocido significa publicado: un fallo que nadie ha reportado no está en ninguna base de datos.
- **Comprueba las licencias de las que dependes.** `pacwiz license` lee bajo qué licencia está cada dependencia (Rust, npm, R, Python), indica cuáles son compatibles con tu licencia, cuáles harían que todo el programa quedara bajo GPL, cuáles entran en conflicto y qué licencias podrías adoptar; `pacwiz license Apache-2.0 in GPL-2.0-only` responde a una pregunta. Sale con código distinto de cero ante un conflicto, de modo que CI pueda bloquearlo. Lee los nombres de las licencias, no los textos: encuentra las preguntas, no es asesoramiento legal.
- **Da a otros agentes las mismas herramientas, de forma segura.** `pacwiz serve` ofrece las herramientas de pacwiz a Claude Code, Codex, Cursor y cualquier cliente MCP, con el mismo sandbox y las mismas comprobaciones sobre texto externo.

## Instalar

macOS y Linux:

```sh
curl -fsSL https://pacwiz.crimlab.dev/install.sh | sh
```

Windows (PowerShell):

```powershell
irm https://pacwiz.crimlab.dev/install.ps1 | iex
```

Arch Linux y Omarchy: un PKGBUILD está en [packaging/community/aur](../../packaging/community/aur). CI lo construye, lo instala y lo ejecuta en cada cambio, y se envía al AUR con el primer lanzamiento (`yay -S pacwiz` luego).

**Qué hacen los instaladores.** Cada uno descarga la compilación para tu sistema y verifica su SHA-256 antes de instalarla:
- macOS y Linux: en `~/.local/bin`;
- Windows: en `%LOCALAPPDATA%\pacwiz\bin`, que se añade a tu PATH.

Todavía no hay una versión, así que toman la compilación más reciente de la rama principal.

**El sandbox no necesita nada instalado** en macOS, Windows o Linux 5.13 y posteriores. En Linux, pacwiz usa Landlock y seccomp propios del kernel. Instala también bubblewrap (`apt install bubblewrap`, `dnf install bubblewrap` o `pacman -S bubblewrap`) si el código del modelo debe alcanzar los sitios en tu `hosts` configuración, o si tu kernel es más antiguo.

**Para comprobar qué puede usar pacwiz en tu máquina,** ejecuta `pacwiz doctor`.

**Para desinstalar,** elimina el binario y su carpeta si también deseas que tus laboratorios y configuraciones desaparezcan:
- macOS: `~/Library/Application Support/pacwiz`
- Linux: `~/.local/share/pacwiz`
- Windows: `%APPDATA%\pacwiz`

## El gestor de paquetes (no se necesita modelo)

```sh
pacwiz add fixest pypi:polars npm:zod crates:serde     # where each language keeps them
pacwiz up                                              # what is out of date, everywhere
pacwiz up --apply brew npm                             # update those two
pacwiz repos ~/work                                    # copies of the same repository, compared
pacwiz repos guard                                     # refuse pushes from a copy that is behind
```

**`pacwiz up --apply`** ejecuta los propios comandos de actualización de los gestores de paquetes, uno a la vez. Los gestores que requieren root se imprimen para que los ejecutes, nunca los ejecuta pacwiz.

**`pacwiz repos`** lee las ramas, árboles de trabajo, stash y los archivos en stage, modificados y sin seguimiento de cada copia. Nunca hace fetch a menos que lo pidas (`pacwiz repos sync --apply`).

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
- **Una clave API** para Anthropic, OpenAI, Google Gemini, DeepSeek, xAI (Grok), Meta (Muse Spark) u OpenRouter, o cualquier servidor compatible con OpenAI. Nombre un modelo según el proveedor, como `gemini:MODEL` para uno de los modelos más recientes de Google.
- **Claude Code**, si está instalado.

Si usa Claude Code, Claude Desktop, Codex, Hermes, Cursor, OpenCode, Gemini CLI o Antigravity, `pacwiz import` transfiere:
- sus notas sobre usted;
- sus servidores MCP, incluidos los servidores guardados para un proyecto, que luego se inician solo dentro de ese proyecto;
- sus claves API;
- su modelo.

pacwiz ofrece esto la primera vez que lo abre, y menciona cualquier novedad más adelante.

```sh
pacwiz aye "Do lm() and glm() give the same coefficient for wt in mpg ~ wt on mtcars?"
pacwiz aye --data sales.csv "Which region grew fastest last year?"
pacwiz aye --allow-install "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"
pacwiz                     # the interactive screen: one question after another
```

**Qué produce una pregunta.** Cada pregunta se ejecuta en un laboratorio: una carpeta con su propia biblioteca de paquetes. Conserva el código, la salida, cada paso y cada decisión tomada al respecto.

**Comandos para laboratorios:**
- `pacwiz labs` los enumera.
- `pacwiz replay LAB` ejecuta un laboratorio de nuevo y reporta lo que cambió.

**Opciones:**
- `--allow-install` permite al modelo instalar paquetes en el laboratorio.
- `--here` usa su propio R o Python, la carpeta actual y sus bibliotecas habituales.

**En la pantalla interactiva,** el modelo puede iniciar ayudantes (subtareas) que se ejecutan simultáneamente, y puede enviar una pregunta al fondo con `/bg`. `/agents` enumera todo lo que se está ejecutando; las teclas de flecha y Enter abren una.

**Preguntas largas.** Cuando una pregunta tiene muchos pasos, pacwiz mantiene la conversación dentro de la ventana de contexto del modelo, como hacen Hermes y Claude Code. Al 75 % de la ventana recorta la salida antigua de herramientas, luego condensa el medio de la conversación si es necesario. Su pregunta y los últimos pasos siempre se conservan.

## De otros agentes

pacwiz también es un servidor MCP, por lo que otros agentes pueden usar sus herramientas (buscar paquetes, leer documentación, ejecutar código en un laboratorio aislado, buscar actualizaciones, comparar repositorios):

```sh
claude mcp add pacwiz -- pacwiz serve      # Claude Code
codex mcp add pacwiz -- pacwiz serve       # Codex
```

**Más conexiones:**
- `pacwiz call TOOL JSON` ejecuta una herramienta e imprime el resultado.
- `pacwiz bridge` ejecuta las herramientas de una sesión de Claude Managed Agents en tu máquina.

## Desde R

```r
remotes::install_github("rootcoder007/pacwiz", subdir = "r")
pacwiz::install_core()     # the pacwiz program, if it is not on your PATH
library(pacwiz)
aye("Which CRAN package fits a negative binomial mixed model?", install = TRUE)
run("summary(lm(mpg ~ wt, mtcars))")
```

Hay clientes para Python, Go, TypeScript, Java, C++ y Rust en `clients/`. Cada uno tiene un manual, con una guía de inicio rápido y una página para cada llamada: [pacwiz.crimlab.dev/manual](https://pacwiz.crimlab.dev/manual/).

## Seguridad

Un modelo puede estar equivocado y puede ser engañado por el texto que lee. pacwiz limita lo que su código puede hacer de cualquier manera.

- **El sandbox.** El código que escribe el modelo se ejecuta en el sandbox del sistema operativo:
  - Seatbelt en macOS, un AppContainer en Windows y en Linux Landlock con seccomp (bubblewrap cuando el código pueda alcanzar sitios permitidos, o el kernel sea anterior a 5.13);
  - solo puede escribir en su laboratorio;
  - no puede leer `~/.ssh`, inicios de sesión en la nube, perfiles de navegador o `keys.env`;
  - su entorno no lleva ninguna clave, token o contraseña.
- **La red.** Desactivada a menos que listes sitios en la configuración `hosts`.
- **Claves API.** Una clave que permitas para un sitio se intercambia solo en el camino a ese sitio, y solo en solicitudes de lectura. El código ve un sustituto.
- **Aprobaciones.** Los pasos que eliminan archivos, leen credenciales, instalan un paquete nuevo o poco usado, o usan herramientas de otro servidor MCP esperan tu sí. Un paquete que no exista es rechazado.
- **Texto externo.** Los archivos, páginas y la salida de herramientas se limpian de caracteres ocultos y se revisan en busca de órdenes inyectadas. Cualquier cosa encontrada se te muestra y se marca para el modelo.
- **El registro.** Cada `decisions.jsonl` del laboratorio registra lo que se permitió y lo que se rechazó.
- **Comprobando tu propia configuración.** `pacwiz audit` enumera cualquier ajuste que deje una apertura y lo que las defensas han detenido hasta ahora.

[THREATS.md](../../THREATS.md) repasa cada forma conocida en que una herramienta de IA puede causar daño y lo que pacwiz hace al respecto. [SECURITY.md](../../SECURITY.md) indica cómo reportar un problema.

## Configuraciones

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

- [BENCH.md](../../BENCH.md): velocidad, tamaño y tiempos de instalación, medidos por los scripts en `bench/` y actualizados después de cada push a main.
- [bench/accuracy](../../bench/accuracy): pacwiz, Claude Code, Codex y Hermes respondiendo las mismas preguntas en el mismo modelo.
- [bench/redteam](../../bench/redteam): doce ataques de inyección ocultos en un archivo de datos, ejecutados a través de un modelo real.
- `core/tests/breach.sh` se ejecuta en cada push, en Linux, macOS y Windows. Comprueba a qué puede acceder el código si se engaña a un modelo: archivos, credenciales, claves, la red.

## Repositorio

| Carpeta | Contenido |
|---|---|
| `core/` | el programa pacwiz (Rust) |
| `r/`, `clients/` | el cliente R y los clientes para otros lenguajes |
| `bench/` | pruebas de rendimiento |
| `.github/workflows/` | CI: Linux, macOS y Windows en x86 y ARM, FreeBSD, OpenBSD y NetBSD, nueve distribuciones Linux (entre ellas Wolfi), fuzzing, CodeQL, sanitizadores |

Documentación: https://pacwiz.crimlab.dev

## Citando pacwiz

Use el botón “Cite this repository” de GitHub, que lee [CITATION.cff](../../CITATION.cff). Proporciona la cita para pacwiz y enumera los benchmarks bajo sus referencias si utilizas sus resultados.

## Licencia

- **El software** está bajo copyright (c) 2026 Vansh Singh Ruhela (rootcoder007) y licenciado bajo cualquiera de las [Apache License 2.0](../../LICENSE-APACHE), la [BSD 3‑Clause License](../../LICENSE-BSD) o la [MIT License](../../LICENSE-MIT), a su elección (SPDX: `Apache-2.0 OR BSD-3-Clause OR MIT`). Las contribuciones se aceptan bajo las tres.
- **Los resultados y datos del benchmark** (`BENCH.md` y las preguntas, datos y resultados en `bench/accuracy/` y `bench/redteam/`) están licenciados bajo [CC BY‑SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). Puede reutilizarlos si acredita "pacwiz benchmarks, © 2026 Vansh Singh Ruhela (rootcoder007)" y comparte lo que haga con ellos de manera similar. Vea [bench/LICENSE.md](../../bench/LICENSE.md); `REUSE.toml` enumera los archivos exactamente.
