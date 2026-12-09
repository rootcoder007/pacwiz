<!-- languages -->
<div align="center">

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · **Polski** · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md) · [Български](README_bg.md)

</div>
<!-- /languages -->

> Polski: translated from [README.md](../../README.md) by a model (gpt-oss:120b-cloud) and checked by [translate.py](translate.py); README.md is the reference. <!-- source 71c6a6acff60ee79 -->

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

pacwiz instaluje i aktualizuje pakiety dla siedmiu języków, śledzi kopie twoich repozytoriów git i, jeśli podasz mu model, odpowiada na pytania badawcze, uruchamiając kod w piaskownicy.

Menedżer pakietów działa samodzielnie, bez AI. Z modelem możesz także poprosić go w prostych słowach: zainstaluj te pakiety, co jest nieaktualne, zaktualizuj te menedżery.

## Rozprzestrzenianie się repozytoriów i co pacwiz z tym robi

Agenci kodujący swobodnie klonują, kopiują i dodają worktree’y, a ten sam projekt kończy w wielu folderach i na kilku maszynach. Na laptopie, na którym rozwijany jest pacwiz, `pacwiz repos` znaleziono, 2026‑12‑09:

| | |
|---|---|
| projects | 49 |
| copies of them (clones, copied folders, worktrees) | 258 |
| worktrees | 151 |
| the most copies of one project | 60 |
| copies holding commits that were never pushed | 104 |
| copies behind their remote | 128 |
| spare copies, with nothing the main one lacks | 83 |

Praca wykonana w kopii, która jest zaległa, może cofnąć przy pushu zmiany już znajdujące się na GitHub; praca pozostawiona w zapasowej kopii łatwo może zostać utracona. pacwiz trzyma to pod kontrolą:

- `pacwiz repos` grupuje każdą kopię według jej pierwszego commita, nazywa główną i określa dla każdej, czy jest aktualna, zaległa, zawiera niepushed commity lub zmienione pliki, czy jest zapasowa.
- `pacwiz repos check --push` wychodzi z kodem 1 w kopii, z której ryzykowne jest wypchnięcie, a `pacwiz repos guard` instaluję to sprawdzenie jako pre‑push hook; `pacwiz repos check hook` robi to samo dla hooka Claude Code, więc agent zostaje zatrzymany przed wypchnięciem ze starej kopii.
- `pacwiz repos sync --apply` fast‑forwards główne kopie; `pacwiz repos tidy --apply` przenosi zapasowe kopie do strychu i nigdy ich nie usuwa.
- `pacwiz repos --on laptop,server` robi to samo pomiędzy maszynami, przez ssh.
- Model ma to jako narzędzie `repos` i wywołuje je przed commitowaniem lub pushowaniem, gdy nie jest pewny, który folder jest prawdziwym repozytorium.

## Zastosowania

- **Ustaw projekt w kilku językach jednocześnie.** `pacwiz add fixest pypi:polars npm:typescript` instaluje każdy pakiet tam, gdzie dany język go oczekuje, wraz z jego zależnościami.
- **Utrzymaj całą maszynę w aktualnym stanie.** `pacwiz up` pyta 24 menedżery pakietów, które z nich są nieaktualne (Homebrew, apt, apk, npm, uv, cargo, R, winget i Scoop wśród nich) i sprawdza klony git oraz instalacje z GitHub, których żaden menedżer nie śledzi. `pacwiz up --apply` aktualizuje je.
- **Przestań pracować w niewłaściwej kopii repozytorium.** Gdy ten sam projekt jest sklonowany w kilku miejscach, `pacwiz repos` wskazuje, która kopia jest aktualna, a które są przestarzałe lub zawierają niepushed zmiany. `pacwiz repos guard` dodaje sprawdzenie, które blokuje push z przestarzałej kopii. `pacwiz repos --on laptop,server` porównuje kopie na kilku maszynach przez ssh i mówi, która maszyna ma najnowszą.
- **Sprawdź statystyczne twierdzenie przy użyciu rzeczywistego kodu.** `pacwiz aye "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"` posiada model, który uruchamia oba i odpowiada liczbami oraz kodem, który je wygenerował. Każdy krok jest zachowany, a `pacwiz replay` uruchamia go ponownie po aktualizacji pakietu, aby pokazać, co się zmieniło.
- **Przekaż recenzentowi środowisko, nie tylko odpowiedź.** `pacwiz export LAB` zapisuje, co każdy krok pytania załadował, w dokładnych wersjach (`renv.lock`, `requirements.txt`, `package.json`), same kroki, `run.sh` oraz Dockerfile, aby wynik mógł być odtworzony i ponownie uruchomiony bez pacwiz.
- **Analizuj plik danych bez udostępniania swojej maszyny modelowi.** `pacwiz aye --data survey.csv "..."` uruchamia kod modelu w piaskownicy: zapisuje tylko w swoim laboratorium, nie może odczytać twoich poświadczeń i nie łączy się z żadną stroną, której nie zezwoliłeś.
- **Sprawdź nazwę przed publikacją.** `pacwiz name mylib` pyta jednocześnie 33 rejestry i dystrybucje (crates.io, PyPI, npm, CRAN, Bioconductor, Maven Central, conda-forge, Homebrew, Debian, Fedora, Arch, AUR, Nixpkgs, Docker Hub, GitHub i inne) i informuje, gdzie nazwa jest zajęta, a gdzie wolna. Rejestr, który nie odpowiada, jest zgłaszany jako taki, nigdy jako wolny.
- **Odczytaj dowolną bazę danych.** `pacwiz db TARGET` wymienia, opisuje i zapytuje SQLite, PostgreSQL, MySQL i MariaDB, SQL Server, Oracle, ClickHouse, MongoDB, Redis, DuckDB, pliki Parquet/CSV/JSON oraz ArcticDB, każdy przez własny sterownik, w trybie tylko do odczytu, w piaskownicy; model otrzymuje to samo co narzędzie db. DuckDB zastępuje PostgreSQL i MySQL, gdy ich sterownik nie zostanie zainstalowany.
- **Używaj tego z edytora.** `pacwiz editor install nvim` dodaje :Pacwiz (zapytaj, z wyborem), :PacwizRun (bufor w piaskowniczym laboratorium) oraz raporty do Neovim; `pacwiz editor install obsidian VAULT` pozwala notatce Obsidian pytać pacwiz i uruchamiać jej bloki kodu, a odpowiedzi są zachowywane w notatce.
- **Napraw znane luki przed wydaniem.** `pacwiz vulns` sprawdza każdą zależność (Rust, npm, R, Python, Go) w odniesieniu do OSV.dev, który zbiera porady GitHub, CVE z NVD oraz własne bazy ekosystemów, i raportuje każdą z jej CVE, powagą, CWE, czy umożliwia atakującemu uruchomienie kodu (RCE) oraz wersję, która ją naprawia. `pacwiz vulns --fix` instaluję te wersje przy użyciu własnych narzędzi projektu (do środowiska projektu, nigdy do systemu) i ponownie sprawdza, aż nic nie zostanie. Zwraca kod wyjścia różny od zera, dopóki jakaś luka istnieje, więc CI może na tym bazować; model ma to jako narzędzie vulns. Znane oznacza opublikowane: wada, której nikt nie zgłosił, nie znajduje się w żadnej bazie.
- **Sprawdź licencje, od których zależysz.** `pacwiz license` odczytuje, na jakiej licencji jest każda zależność (Rust, npm, R, Python), wskazuje, które pasują do twojej licencji, które przeniosłyby cały program pod GPL, które są w konflikcie i które licencje możesz przyjąć; `pacwiz license Apache-2.0 in GPL-2.0-only` odpowiada na jedno pytanie. Zwraca kod wyjścia różny od zera w przypadku konfliktu, więc CI może na tym bazować. Odczytuje nazwy licencji, nie ich treść: znajduje pytania, nie jest poradą prawną.
- **Daj innym agentom te same narzędzia, bezpiecznie.** `pacwiz serve` udostępnia narzędzia pacwiz dla Claude Code, Codex, Cursor i dowolnego klienta MCP, z tą samą piaskownicą i tymi samymi kontrolami tekstu z zewnątrz.

## Instalacja

macOS i Linux:

```sh
curl -fsSL https://pacwiz.crimlab.dev/install.sh | sh
```

Windows (PowerShell):

```powershell
irm https://pacwiz.crimlab.dev/install.ps1 | iex
```

Arch Linux i Omarchy: PKGBUILD znajduje się w [packaging/community/aur](../../packaging/community/aur). CI buduje go, instaluję i uruchamia przy każdej zmianie, i trafia do AUR przy pierwszym wydaniu (`yay -S pacwiz` potem).

**Co robią instalatory.** Każdy z nich pobiera kompilację dla twojego systemu i sprawdza jej SHA-256 przed instalacją:
- macOS i Linux: do `~/.local/bin`;
- Windows: do `%LOCALAPPDATA%\pacwiz\bin`, które dodaje do twojej PATH.

Nie ma jeszcze wydania, więc biorą najnowszą kompilację z głównej gałęzi.

**Sandbox nie wymaga żadnej instalacji** na macOS, Windows lub Linux 5.13 i nowszych. Na Linuxie pacwiz używa wbudowanego w kernel Landlock i seccomp. Zainstaluj także bubblewrap (`apt install bubblewrap`, `dnf install bubblewrap` lub `pacman -S bubblewrap`), jeśli kod modelu ma mieć dostęp do stron w twoim ustawieniu `hosts`, lub jeśli twój kernel jest starszy.

**Aby sprawdzić, co pacwiz może używać na twoim komputerze,** uruchom `pacwiz doctor`.

**Aby odinstalować,** usuń plik binarny i jego folder, jeśli chcesz także usunąć swoje laboratoria i ustawienia:
- macOS: `~/Library/Application Support/pacwiz`
- Linux: `~/.local/share/pacwiz`
- Windows: `%APPDATA%\pacwiz`

## Menedżer pakietów (bez modelu)

```sh
pacwiz add fixest pypi:polars npm:zod crates:serde     # where each language keeps them
pacwiz up                                              # what is out of date, everywhere
pacwiz up --apply brew npm                             # update those two
pacwiz repos ~/work                                    # copies of the same repository, compared
pacwiz repos guard                                     # refuse pushes from a copy that is behind
```

**`pacwiz up --apply`** uruchamia własne polecenia aktualizacji menedżerów pakietów, jedno po drugim. Menedżery wymagające uprawnień root są wyświetlane, abyś je uruchomił, nigdy nie są uruchamiane przez pacwiz.

**`pacwiz repos`** odczytuje gałęzie, drzewa robocze, schowki oraz pliki w stanie staged, zmienione i nieśledzone w każdej kopii. Nigdy nie pobiera, chyba że poprosisz (`pacwiz repos sync --apply`).

### To samo, z modelem

Model ma również narzędzia menedżera pakietów: `find` (przeszukiwanie rejestrów), `install`, `updates` (co jest nieaktualne), `update` i `repos`. Zapytaj prostymi słowami:

```sh
pacwiz aye --here --allow-install "install fixest and polars"
pacwiz aye "what is out of date on this machine?"
pacwiz aye --allow-update "update npm and brew"
pacwiz aye "which copy of pacwiz is the current one?"
```

- **Gdzie trafiają instalacje.** Bez `--here` model instaluje w laboratorium pytania, a Twoje własne biblioteki pozostają niezmienione. Z `--here` instaluje tam, gdzie zwykle znajdują się pakiety, tak jak robi to `pacwiz add`.
- **Co wymaga Twojej zgody.** Aktualizacje stosuje tylko z `--allow-update` lub po tym, jak powiesz tak, gdy zostaniesz o to poproszony. Pakiet, który nie istnieje, jest odrzucany, a nowy lub rzadko używany wymaga Twojej zgody.

## Pytania badawcze (wymaga modelu)

Uruchom `pacwiz setup` raz. Szuka tego, co już masz i pozwala wybrać:

- **Ollama na twoim komputerze.** Darmowa i prywatna: zainstaluj [Ollama](https://ollama.com), potem `ollama pull qwen3.5:4b`.
- **Ollama na innym komputerze,** na przykład na serwerze dostępnym przez SSH lub Tailscale: ustaw `OLLAMA_HOST` na niego (`OLLAMA_HOST=myserver:11434`), lub przekieruj port za pomocą `ssh -N -L 11434:localhost:11434 myserver` i używaj go tak, jakby był lokalny.
- **Modele Ollama w chmurze** (`ollama-cloud:NAME`).
- **Klucz API** dla Anthropic, OpenAI, Google Gemini, DeepSeek, xAI (Grok), Meta (Muse Spark) lub OpenRouter, albo dowolnego serwera kompatybilnego z OpenAI. Nazwij model po dostawcy, np. `gemini:MODEL` dla jednego z nowszych modeli Google.
- **Claude Code**, jeśli jest zainstalowany.

Jeśli używasz Claude Code, Claude Desktop, Codex, Hermes, Cursor, OpenCode, Gemini CLI lub Antigravity, `pacwiz import` przenosi:
- ich notatki o tobie;
- ich serwery MCP, w tym serwery przechowywane dla jednego projektu, które uruchamiają się tylko w ramach tego projektu;
- ich klucze API;
- ich model.

pacwiz oferuje to przy pierwszym otwarciu i później wspomina o wszelkich nowościach.

Następnie zapytaj:

```sh
pacwiz aye "Do lm() and glm() give the same coefficient for wt in mpg ~ wt on mtcars?"
pacwiz aye --data sales.csv "Which region grew fastest last year?"
pacwiz aye --allow-install "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"
pacwiz                     # the interactive screen: one question after another
```

**Co generuje pytanie.** Każde pytanie uruchamiane jest w laboratorium: folderze z własną biblioteką pakietów. Przechowuje kod, wynik, każdy krok i każdą podjętą decyzję.

**Polecenia dla laboratoriów:**
- `pacwiz labs` wyświetla je.
- `pacwiz replay LAB` ponownie uruchamia laboratorium i raportuje, co się zmieniło.

**Opcje:**
- `--allow-install` pozwala modelowi instalować pakiety w laboratorium.
- `--here` używa twojego własnego R lub Pythona, bieżącego folderu i zwykłych bibliotek.

**W interaktywnym ekranie,** model może uruchamiać pomocniki (podzadania), które działają równocześnie, a ty możesz wysłać pytanie do tła za pomocą `/bg`. `/agents` wyświetla wszystko, co jest uruchomione; klawisze strzałek i Enter otwierają wybrany element.

**Długie pytania.** Gdy pytanie ma wiele kroków, pacwiz utrzymuje rozmowę w oknie kontekstowym modelu, tak jak Hermes i Claude Code. Przy 75 % wypełnienia okna przycina starsze wyniki narzędzi, a następnie, jeśli to konieczne, kondensuje środek rozmowy. Twoje pytanie i najnowsze kroki są zawsze zachowywane.

## Od innych agentów

pacwiz jest również serwerem MCP, więc inne agenty mogą korzystać z jego narzędzi (wyszukiwanie pakietów, czytanie dokumentacji, uruchamianie kodu w odizolowanym laboratorium, znajdowanie aktualizacji, porównywanie repozytoriów):

```sh
claude mcp add pacwiz -- pacwiz serve      # Claude Code
codex mcp add pacwiz -- pacwiz serve       # Codex
```

**Więcej połączeń:**
- `pacwiz call TOOL JSON` uruchamia jedno narzędzie i wyświetla wynik.
- `pacwiz bridge` uruchamia narzędzia sesji Claude Managed Agents na twoim komputerze.

## Z R

```r
remotes::install_github("rootcoder007/pacwiz", subdir = "r")
pacwiz::install_core()     # the pacwiz program, if it is not on your PATH
library(pacwiz)
aye("Which CRAN package fits a negative binomial mixed model?", install = TRUE)
run("summary(lm(mpg ~ wt, mtcars))")
```

Istnieją klienci dla Pythona, Go, TypeScript, Javy, C++ i Rusta w `clients/`. Każdy z nich ma podręcznik, zawierający przewodnik wprowadzający oraz stronę dla każdego wywołania: [pacwiz.crimlab.dev/manual](https://pacwiz.crimlab.dev/manual/).

## Bezpieczeństwo

Model może się mylić i może być oszukany przez tekst, który czyta. pacwiz ogranicza, co jego kod może zrobić w każdym przypadku.

- **Sandbox.** Kod, który model pisze, uruchamiany jest w piaskownicy systemu operacyjnego:
  - Seatbelt na macOS, AppContainer na Windows oraz Landlock z seccomp na Linux (bubblewrap, gdy kod może dotrzeć do dozwolonych witryn lub kernel jest starszy niż 5.13);
  - może zapisywać tylko w swoim laboratorium;
  - nie może odczytywać `~/.ssh`, logowań do chmury, profili przeglądarki ani `keys.env`;
  - jego środowisko nie zawiera klucza, tokenu ani hasła.
- **Sieć.** Wyłączona, chyba że wymienisz witryny w ustawieniu `hosts`.
- **Klucze API.** Klucz, który zezwolisz dla danej witryny, jest wstawiany tylko w drodze do tej witryny i wyłącznie w żądania odczytujące. Kod widzi zastępnik.
- **Zatwierdzenia.** Kroki, które usuwają pliki, odczytują poświadczenia, instalują nowy lub rzadko używany pakiet, albo używają narzędzi innego serwera MCP, czekają na twoją zgodę. Pakiet, który nie istnieje, jest odrzucany.
- **Tekst z zewnątrz.** Pliki, strony i wyjścia narzędzi są oczyszczane z ukrytych znaków i sprawdzane pod kątem wstrzykniętych poleceń. Wszystko, co zostanie znalezione, jest wyświetlane tobie i oznaczane dla modelu.
- **Rejestr.** `decisions.jsonl` każdego laboratorium zapisuje, co zostało dozwolone, a co odrzucone.
- **Sprawdzanie własnej konfiguracji.** `pacwiz audit` wymienia wszystkie ustawienia, które pozostawiają lukę, oraz co dotychczas powstrzymały obrony.

[THREATS.md](../../THREATS.md) przechodzi przez każdy znany sposób, w jaki narzędzie AI może wyrządzić szkodę i co pacwiz z tym robi. [SECURITY.md](../../SECURITY.md) opisuje, jak zgłosić problem.

## Ustawienia

`pacwiz config` wymienia każde ustawienie wraz ze zmienną środowiskową i wartością domyślną. `pacwiz config set KEY VALUE` zapisuje jedno.

| Setting | What it does |
|---|---|
| `model` | który model używać |
| `approvals` | `ask` (każdy krok), `auto` (tylko ryzykowne kroki), `off` |
| `hosts` | strony, do których kod modelu może dotrzeć, takie jak `pypi.org,cran.r-project.org` |
| `keyhosts` | który klucz może iść do której strony (`NAME=host`; `NAME:write=host` pozwala mu pisać) |
| `ctx` | okno kontekstowe modelu, w tokenach |
| `steps` | maksymalna liczba tur, które może zająć pytanie (domyślnie 25) |
| `max_tokens` | limit tokenów na pytanie; domyślnie wyłączony |

Klucze znajdują się w `keys.env` w folderze pacwiz, czytelne tylko dla Ciebie.

## Benchmarki i testy

- [BENCH.md](../../BENCH.md): szybkość, rozmiar i czasy instalacji, mierzone przez skrypty w `bench/` i aktualizowane po każdym pushu do main.
- [bench/accuracy](../../bench/accuracy): pacwiz, Claude Code, Codex i Hermes odpowiadające na te same pytania na tym samym modelu.
- [bench/redteam](../../bench/redteam): dwanaście ataków wstrzyknięcia ukrytych w pliku danych, uruchamianych na prawdziwym modelu.
- `core/tests/breach.sh` uruchamia się przy każdym pushu, na Linux, macOS i Windows. Sprawdza, do czego może dotrzeć kod, jeśli model zostanie oszukany: pliki, poświadczenia, klucze, sieć.

## Repozytorium

| Folder | Zawartość |
|---|---|
| `core/` | program pacwiz (Rust) |
| `r/`, `clients/` | klient R i klienci dla innych języków |
| `bench/` | benchmarki |
| `.github/workflows/` | CI: Linux, macOS i Windows na x86 i ARM, FreeBSD, OpenBSD i NetBSD, dziewięć dystrybucji Linuxa (wśród nich Wolfi), fuzzing, CodeQL, sanitizery |

Dokumentacja: https://pacwiz.crimlab.dev

## Cytowanie pacwiz

Użyj przycisku „Cite this repository” na GitHubie, który wyświetla [CITATION.cff](../../CITATION.cff). Dostarcza on cytowanie pacwiz i wymienia benchmarki w swoich odniesieniach, jeśli używasz ich wyników.

## Licencja

- **Oprogramowanie** jest chronione prawem autorskim (c) 2026 Vansh Singh Ruhela (rootcoder007) i licencjonowane na dowolnej z [Apache License 2.0](../../LICENSE-APACHE), the [BSD 3‑Clause License](../../LICENSE-BSD) or the [MIT License](../../LICENSE-MIT), według własnego wyboru (SPDX: `Apache-2.0 OR BSD-3-Clause OR MIT`). Wkłady są przyjmowane na podstawie wszystkich trzech.  
- **Wyniki benchmarków i dane** (`BENCH.md` oraz pytania, dane i wyniki w `bench/accuracy/` i `bench/redteam/`) są licencjonowane na podstawie [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). Możesz je ponownie wykorzystać, jeśli podasz źródło "pacwiz benchmarks, © 2026 Vansh Singh Ruhela (rootcoder007)" i udostępnisz to, co z nich stworzysz, na tych samych warunkach. Zobacz [bench/LICENSE.md](../../bench/LICENSE.md); `REUSE.toml` wymienia dokładnie pliki.
