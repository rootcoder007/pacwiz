<!-- languages -->
<div align="center">

<sub>[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · **Polski** · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md) · [Български](README_bg.md)</sub>

</div>
<!-- /languages -->

> Polski: translated from [README.md](../../README.md) by a model (gpt-oss:120b-cloud) and checked by [translate.py](translate.py); README.md is the reference. <!-- source ac4a06f0f14ae567 -->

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

pacwiz instaluje i aktualizuje pakiety dla siedmiu języków, śledzi kopie twoich repozytoriów git i, jeśli podasz mu model, odpowiada na pytania badawcze, uruchamiając kod w piaskownicy.

Menedżer pakietów działa samodzielnie, bez AI. Z modelem możesz także poprosić go prostymi słowami: zainstaluj te pakiety, co jest nieaktualne, zaktualizuj te menedżery.

## Rozprzestrzenianie się repozytoriów i co robi w tym pacwiz

Agenci kodujący swobodnie klonują, kopiują i dodają worktree'y, a ten sam projekt kończy w wielu folderach i na kilku maszynach. Na maszynie, na której rozwijany jest pacwiz, `pacwiz repos` znaleziono, 9 grudnia 2026:

| | |
|---|---|
| projekty | 49 |
| kopie (klony, skopiowane foldery, worktree'y) | 258 |
| worktree'y | 151 |
| najwięcej kopii jednego projektu | 60 |
| kopie zawierające commity, które nigdy nie zostały wypchnięte | 104 |
| kopie zalegające za remote'em | 128 |
| zapasowe kopie, nie posiadające niczego, czego brakuje głównej | 83 |

Praca wykonana w kopii, która jest zaległa, może przy wypchnięciu cofnąć zmiany już znajdujące się na GitHub; praca pozostawiona w zapasowej kopii łatwo może zostać utracona. pacwiz trzyma to pod kontrolą:

- `pacwiz repos` grupuje każdą kopię według jej pierwszego commita, nazywa główną i określa dla każdej, czy jest aktualna, zaległa, zawiera niepushed commity lub zmienione pliki, czy jest zapasowa.
- `pacwiz repos check --push` wychodzi z kodem 1 w kopii, z której ryzykowne jest wypchnięcie, a `pacwiz repos guard` instaluje to sprawdzenie jako pre-push hook; `pacwiz repos check hook` robi to samo dla hooka Claude Code, więc agent zostaje zatrzymany zanim wypchnie z przestarzałej kopii.
- `pacwiz repos sync --apply` przyspiesza (fast-forwards) główne kopie; `pacwiz repos tidy --apply` przenosi zapasowe kopie do strychu i nigdy ich nie usuwa.
- `pacwiz repos --on machine1,machine2` robi to samo pomiędzy maszynami, przez ssh.
- Model posiada to jako narzędzie `repos` i wywołuje je przed commitowaniem lub wypchnięciem, gdy nie jest pewny, który folder jest prawdziwym repozytorium.

## Zastosowania

- **Ustaw projekt w kilku językach jednocześnie.** `pacwiz add fixest pypi:polars npm:typescript` instaluję każdy pakiet tam, gdzie dany język go oczekuje, wraz z jego zależnościami. Pakiet już obecny, ale starszy niż najnowsze wydanie (CRAN, r-universe, GitHub, PyPI, npm, crates.io, Go, RubyGems) zostaje zaktualizowany, a pacwiz o tym informuje, zamiast pozostawiać starą kopię, bo coś jest zainstalowane. Ich zależności, które mają nowsze wydanie (R i Python), są wymienione i również proponowane; `pacwiz add --deps` aktualizuje je bez pytania.
- **Utrzymaj cały komputer w najnowszej wersji.** `pacwiz up` pyta 24 menedżery pakietów, które zna, co jest nieaktualne (Homebrew, apt, apk, npm, uv, cargo, R, winget i Scoop wśród nich) i sprawdza klony git oraz instalacje z GitHub, których żaden menedżer nie śledzi. `pacwiz up --apply` aktualizuje je.
- **Przestań pracować w niewłaściwej kopii repozytorium.** Gdy ten sam projekt jest sklonowany w kilku miejscach, `pacwiz repos` wskazuje, która kopia jest aktualna, a które są starsze lub zawierają niepushedowane zmiany. `pacwiz repos guard` dodaje sprawdzenie, które blokuje push z przestarzałej kopii. `pacwiz repos --on machine1,machine2` porównuje kopie na kilku maszynach przez ssh i mówi, która maszyna ma najnowszą.
- **Sprawdź twierdzenie statystyczne przy użyciu prawdziwego kodu.** `pacwiz aye "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"` ma model uruchomiony i odpowiada liczbami oraz kodem, który je wygenerował. Każdy krok jest zachowany, a `pacwiz replay` uruchamia go ponownie po aktualizacji pakietu, aby pokazać, co się zmieniło.
- **Przekaż recenzentowi środowisko, nie tylko odpowiedź.** `pacwiz export LAB` zapisuje, co każdy krok pytania załadował, w dokładnych wersjach (`renv.lock`, `requirements.txt`, `package.json`), same kroki, `run.sh` oraz Dockerfile, aby wynik mógł być odtworzony i uruchomiony ponownie bez pacwiz.
- **Analizuj plik danych bez udostępniania swojej maszyny modelowi.** `pacwiz aye --data survey.csv "..."` uruchamia kod modelu w piaskownicy: zapisuje tylko w swoim laboratorium, nie może odczytać twoich poświadczeń i nie łączy się z żadną stroną, której nie zezwoliłeś.
- **Sprawdź nazwę przed publikacją.** `pacwiz name mylib` pyta jednocześnie 33 rejestry i dystrybucje (crates.io, PyPI, npm, CRAN, Bioconductor, Maven Central, conda-forge, Homebrew, Debian, Fedora, Arch, AUR, Nixpkgs, Docker Hub, GitHub i inne) i informuje, gdzie nazwa jest zajęta, a gdzie wolna. Rejestr, który nie odpowiada, jest zgłaszany jako taki, nigdy jako wolny.
- **Odczytaj dowolną bazę danych.** `pacwiz db TARGET` wymienia, opisuje i zapytuje SQLite, PostgreSQL, MySQL i MariaDB, SQL Server, Oracle, ClickHouse, MongoDB, Redis, DuckDB, pliki Parquet/CSV/JSON oraz ArcticDB, każdy przez własny sterownik, w trybie tylko do odczytu, w piaskownicy; model otrzymuje to samo co narzędzie db. DuckDB zastępuje PostgreSQL i MySQL tam, gdzie ich sterownik nie zostanie zainstalowany.
- **Używaj tego z edytora.** `pacwiz editor install nvim` dodaje :Pacwiz (zapytaj, z wyborem), :PacwizRun (bufor w piaskowniczym laboratorium) oraz raporty do Neovim; `pacwiz editor install obsidian VAULT` pozwala notatce Obsidian pytać pacwiz i uruchamiać jej bloki kodu, a odpowiedzi są zachowywane w notatce.
- **Napraw znane luki bezpieczeństwa przed wydaniem.** `pacwiz vulns` sprawdza każdą zależność (Rust, npm, R, Python, Ruby, .NET, Go) w odniesieniu do OSV.dev: co pliki lock określają, w folderze i we wszystkich podfolderach (Cargo.lock, package-lock.json, pliki requirements, Gemfile.lock, packages.lock.json, go.sum, renv.lock), nigdy to, co ta maszyna ma zainstalowane. OSV.dev zbiera porady GitHub, CVE z NVD i własne bazy każdego ekosystemu; każde znalezisko zawiera CVE, stopień zagrożenia, CWE, czy pozwala atakującemu uruchomić kod (RCE) oraz wersję, która naprawia problem. `pacwiz vulns --fix` instaluję te wersje przy użyciu własnych narzędzi projektu (do środowiska projektu, nigdy systemowego) i ponownie sprawdza, aż nic nie pozostanie. Zwraca kod wyjścia różny od zera, dopóki coś pozostaje, więc CI może to blokować; model ma to jako narzędzie vulns. `pacwiz vulns --code` czyta twój własny kod, używając reguł bezpieczeństwa Semgrep dla dziewięciu języków oraz reguł pacwiz dla kodu R, Python i Go, który opakowuje bibliotekę kryptograficzną C (niezweryfikowane długości kluczy i buforów, wada znaleziona w rmorie); Semgrep czyta kod i nie uruchamia go, a pacwiz instaluję go w własnym folderze z listy zabezpieczonej hashem. Znane oznacza opublikowane: wada, której nikt nie zgłosił, nie znajduje się w żadnej bazie.
- **Recenzuj pakiet R tak, jak robią to recenzenci rOpenSci i CRAN.** `pacwiz review` uruchamia goodpractice (R CMD check, pokrycie testami linia po linii, złożoność, lintry, sprawdzanie pisowni i ich porady) oraz, dla pakietu zgodnego ze standardami oprogramowania statystycznego rOpenSci (`@srrstats` tagi), srr sprawdza, czy każdy standard jest spełniony. Narzędzia i zależności pakietu trafiają do własnej biblioteki pacwiz, w aktualnych wersjach, nigdy do twojej. Zwraca kod wyjścia różny od zera, dopóki coś wymaga naprawy, więc CI może to blokować. Testy i przykłady pakietu są uruchamiane, tak jakbyś je uruchamiał: dotyczy to twoich własnych pakietów, więc nie jest to narzędzie, które model może wywołać.
- **Sprawdź licencje, od których zależysz.** `pacwiz license` odczytuje, na jakiej licencji jest każda zależność (Rust, npm, R, Python), mówi, które pasują do twojej licencji, które przeniosłyby cały program pod GPL, które są w konflikcie i które licencje możesz przyjąć; `pacwiz license Apache-2.0 in GPL-2.0-only` odpowiada na jedno pytanie. Zwraca kod wyjścia różny od zera przy konflikcie, więc CI może to blokować. Czyta tylko nazwy licencji, nie ich treść: znajduje pytania, nie jest poradą prawną.
- **Udostępnij innym agentom te same narzędzia, bezpiecznie.** `pacwiz serve` oferuje narzędzia pacwiz dla Claude Code, Codex, Cursor i dowolnego klienta MCP, z tą samą piaskownicą i tymi samymi kontrolami tekstu z zewnątrz. W drugą stronę, `pacwiz mcp add rea` daje modelowi pacwiz narzędzia inżynierii wstecznej [REA](https://github.com/morluto/rea)'s reverse‑engineering tools, i `pacwiz mcp add sculta` [Sculta](https://github.com/wrong-nebula/sculta)'s 3D modelling; każdy serwer MCP może być dodany w ten sam sposób.

## Requirements

| | |
|---|---|
| **Systemy** | Linux (x86_64, aarch64; glibc lub musl), macOS (Apple silicon, Intel), Windows (x86_64, arm64): gotowe do użycia. FreeBSD, OpenBSD i NetBSD: budowane ze źródeł przez instalator (CI buduje i testuje wszystkie trzy). |
| **Piaskownica** | Nic nie trzeba instalować na macOS (Seatbelt), Windows (AppContainer) ani na Linuksie 6.2 i nowszym (Landlock i seccomp). Na Linuksie pacwiz używa bubblewrap, gdy jest zainstalowany, i potrzebuje go, aby kod modelu mógł dotrzeć do stron w twoim ustawieniu `hosts` lub na starszym kernelu. Bez działającej piaskownicy kod modelu nie uruchamia się (`PACWIZ_SANDBOX=off` uruchamia go bez niej). Na Windowsie dostęp do dozwolonych stron wymaga jednorazowego zwolnienia loopback, które wymaga administratora. |
| **Model** (tylko do pytań) | Ollama, na twoim komputerze lub innym; lub klucz API dla Anthropic, OpenAI, Google Gemini, DeepSeek, xAI Grok, Meta Muse, Amazon Bedrock (otwarto‑wagowy Ergo Amazona) lub OpenRouter; lub Claude Code. Menedżer pakietów, `repos`, `name`, `license`, `vulns` i `db` nie potrzebują żadnego. |
| **Języki** (tylko te, których używasz) | R 4.1+; Python 3.9+ (uv przyspiesza instalacje); Node.js 22.6+ (TypeScript działa natywnie od 22.6); Go; Rust; Java (JDK, dla agenta proxy); Ruby. `git` dla `pacwiz repos`, `ssh` dla `--on`. |
| **Klienci** | R 4.1+, Python 3.9+, Node.js 22.6+, Go 1.26+, Java 11+, C++17, Rust 1.80+, Ruby 3.1+, .NET 8+, każdy z programem pacwiz na `PATH`. |
| **Budowanie ze źródeł** | Rust 1.88+ (`cargo`), oraz `git` lub narzędzie do pobierania. |

`pacwiz doctor` informuje, co znalazło na twoim komputerze.

## Install

macOS i Linux:

```sh
curl -fsSL https://pacwiz.crimlab.dev/install.sh | sh
```

Brak curl? To samo z wget (działa też busybox), a instalator potem pobiera przy użyciu wget:

```sh
wget -qO- https://pacwiz.crimlab.dev/install.sh | sh
```

Windows (PowerShell):

```powershell
irm https://pacwiz.crimlab.dev/install.ps1 | iex
```

Z `cmd`, lub gdy skrypty nie mogą być uruchamiane z potoku (`curl.exe` jest dostępny w Windows 10 i nowszych):

```bat
curl.exe -fsSLo install.ps1 https://pacwiz.crimlab.dev/install.ps1
powershell -ExecutionPolicy Bypass -File install.ps1
```

**Ręcznie, bez żadnego narzędzia do pobierania:** pobierz plik dla swojego systemu z [najnowszej kompilacji](https://github.com/rootcoder007/pacwiz/releases/tag/dev) w przeglądarce (`pacwiz-linux-x86_64`, `pacwiz-macos-aarch64`, `pacwiz-windows-x86_64.exe` itd.), z jego `.sha256`, sprawdź go (`sha256sum pacwiz-linux-x86_64`, `shasum -a 256` na macOS, `Get-FileHash` na Windows), nadaj mu prawa wykonywalności (`chmod +x`) i umieść go w swoim `PATH` jako `pacwiz`. Każdy plik ma także pakiet Sigstore (`.sigstore.json`) dla `cosign verify-blob`.

**Ze źródeł** (Rust 1.88+): `cargo install --locked --git https://github.com/rootcoder007/pacwiz pacwiz`.

Arch Linux i Omarchy: PKGBUILD znajduje się w [packaging/community/aur](../../packaging/community/aur). CI buduje go, instaluje i uruchamia przy każdej zmianie.

**Co robią instalatory.** Każdy z nich pobiera kompilację dla twojego systemu i sprawdza jej SHA-256 przed instalacją, a także jej podpis Sigstore, gdy [cosign](https://docs.sigstore.dev/cosign/system_config/installation/) jest zainstalowany (`PACWIZ_REQUIRE_SIGNATURE=1` wymaga podpisu):
- macOS i Linux: do `~/.local/bin`;
- Windows: do `%LOCALAPPDATA%\pacwiz\bin`, co dodaje go do twojej PATH.

Nie ma jeszcze wydania, więc używają najnowszej kompilacji z głównej gałęzi.

**Piaskownica nie wymaga niczego zainstalowanego** na macOS, Windows lub Linux 6.2 i nowszych, gdzie pacwiz używa własnych mechanizmów Landlock i seccomp jądra. Zainstaluj także bubblewrap (`apt install bubblewrap`, `dnf install bubblewrap` lub `pacman -S bubblewrap`): pacwiz preferuje go na Linuxie, pozwala kodowi modelu dotrzeć do witryn w twoim `hosts` ustawieniu i jest potrzebny na starszym jądrze. Bez działającej piaskownicy kod modelu nie działa.

**Aby sprawdzić, co pacwiz może używać na twoim komputerze,** uruchom `pacwiz doctor`.

**Aby odinstalować,** usuń plik binarny oraz jego folder, jeśli chcesz usunąć także swoje laboratoria i ustawienia:
- macOS: `~/Library/Application Support/pacwiz`
- Linux: `~/.local/share/pacwiz`
- Windows: `%APPDATA%\pacwiz`

## Po pierwszym wydaniu

Nothing is published yet. Each release will go to these, from the release workflows in this repository (`release.yml`, `publish.yml`, which dry-run every channel before then):

| gdzie | co | jak zainstalujesz |
|---|---|---|
| GitHub Releases | program dla każdego systemu, z SHA-256, podpisami Sigstore, SBOM i pochodzeniem SLSA | instalatory powyżej |
| Homebrew | program (tap `rootcoder007/pacwiz`) | `brew install rootcoder007/pacwiz/pacwiz` |
| crates.io | program i klient Rust | `cargo install pacwiz`; `cargo add pacwiz-client` |
| PyPI | klient Python | `pip install pacwiz` |
| npm | klient TypeScript | `npm install pacwiz` |
| Go | klient Go (tag `clients/go/vX.Y.Z`) | `go get github.com/rootcoder007/pacwiz/clients/go` |
| Maven Central | klient Java | `io.github.rootcoder007:pacwiz` |
| RubyGems | klient Ruby | `gem install pacwiz` |
| NuGet | klient .NET | `dotnet add package Pacwiz` |
| r-universe, then CRAN | klient R | `install.packages("pacwiz", repos = "https://rootcoder007.r-universe.dev")` |
| GitHub Container Registry | obraz Wolfi | `docker run --rm ghcr.io/rootcoder007/pacwiz` |
| AUR | Arch Linux, Omarchy | `yay -S pacwiz` |
| COPR | Fedora, EPEL | `sudo dnf copr enable rootcoder007/pacwiz && sudo dnf install pacwiz` |
| openSUSE Build Service | openSUSE, Debian, Ubuntu | repozytorium na build.opensuse.org |
| Scoop, winget | Windows (manifesty są tworzone przez `publish.yml` i wysyłane przy wydaniu) | `scoop install pacwiz`; `winget install pacwiz` |
| T2 SDE | T2 Linux (pakiet jest przygotowywany, podobnie jak pakiet noqtis, dla lustrzanych serwerów T2 na crimlab.dev i noqtis.dev) | `t2 install pacwiz` |

## Menedżer pakietów (bez modelu)

```sh
pacwiz add fixest pypi:polars npm:zod crates:serde     # where each language keeps them
pacwiz up                                              # what is out of date, everywhere
pacwiz up --apply brew npm                             # update those two
pacwiz repos ~/work                                    # copies of the same repository, compared
pacwiz repos guard                                     # refuse pushes from a copy that is behind
```

**`pacwiz up --apply`** uruchamia własne polecenia aktualizacji menedżerów pakietów, jedno po drugim. Menedżerowie wymagający uprawnień root są wyświetlani do ręcznego uruchomienia, nigdy nie są uruchamiani przez pacwiz.

**`pacwiz repos`** odczytuje gałęzie, drzewa robocze, schowki oraz pliki w stanie staged, zmienione i nieśledzone w każdej kopii. Nigdy nie pobiera danych, chyba że poprosisz (`pacwiz repos sync --apply`).

### To samo, z modelem

Model ma również narzędzia menedżera pakietów: `find` (przeszukiwanie rejestrów), `install`, `updates` (co jest nieaktualne), `update` i `repos`. Zapytaj prostymi słowami:

```sh
pacwiz aye --here --allow-install "install fixest and polars"
pacwiz aye "what is out of date on this machine?"
pacwiz aye --allow-update "update npm and brew"
pacwiz aye "which copy of pacwiz is the current one?"
```

- **Gdzie trafiają instalacje.** Bez `--here` model instaluje w laboratorium pytania, a Twoje własne biblioteki pozostają niezmienione. Z `--here` instaluje tam, gdzie zwykle znajdują się pakiety, tak jak robi to `pacwiz add`.
- **Co wymaga Twojej zgody.** Aktualizacje są stosowane tylko z `--allow-update` lub po Twojej zgodzie, gdy zostaniesz o to poproszony. Pakiet, który nie istnieje, jest odrzucany, a nowy lub rzadko używany wymaga Twojej zgody.

## Pytania badawcze (wymaga modelu)

Uruchom `pacwiz setup` raz. Szuka tego, co już masz i pozwala wybrać:

- **Ollama na twoim komputerze.** Darmowa i prywatna: zainstaluj [Ollama](https://ollama.com), a potem `ollama pull qwen3.5:4b`.
- **Ollama na innym komputerze,** na przykład na serwerze dostępnym przez SSH lub Tailscale: ustaw `OLLAMA_HOST` na niego (`OLLAMA_HOST=myserver:11434`), albo przekieruj port przy pomocy `ssh -N -L 11434:localhost:11434 myserver` i używaj go tak, jakby był lokalny.
- **Modele Ollama w chmurze** (`ollama-cloud:NAME`).
- **Klucz API** dla Anthropic, OpenAI, Google Gemini, DeepSeek, xAI (Grok), Meta (Muse Spark), Amazon Bedrock (`bedrock`, domyślnie otwarte wagi Amazon Ergo 1.0 jako `global.amazon.ergo-1.0`, z `AWS_BEARER_TOKEN_BEDROCK` i `AWS_REGION`) lub OpenRouter, albo dowolnego serwera kompatybilnego z OpenAI. Otwarte wagi Ergo (`Amazon-FMR/Ergo` na Hugging Face) serwowane przez vLLM lub SGLang działają przez trasę kompatybilną z OpenAI. Nazwij model po dostawcy, na przykład `gemini:MODEL` dla jednego z nowszych modeli Google.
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

**Co generuje pytanie.** Każde pytanie uruchamia się w laboratorium: folderze z własną biblioteką pakietów. Przechowuje kod, wynik, każdy krok i każdą podjętą decyzję.

**Polecenia dla laboratoriów:**
- `pacwiz labs` wyświetla je.
- `pacwiz replay LAB` ponownie uruchamia laboratorium i raportuje, co się zmieniło.

**Opcje:**
- `--allow-install` pozwala modelowi instalować pakiety w laboratorium.
- `--here` używa twojego własnego R lub Pythona, bieżącego folderu i zwykłych bibliotek.

**W interaktywnym ekranie,** model może uruchamiać pomocniki (podzadania), które działają jednocześnie, a ty możesz wysłać pytanie do tła przy pomocy `/bg`. `/agents` wyświetla wszystko, co działa; klawisze strzałek i Enter otwierają wybrany element.

**Długie pytania.** Gdy pytanie ma wiele kroków, pacwiz utrzymuje konwersację w oknie kontekstowym modelu, tak jak Hermes i Claude Code. Przy 75 % pojemności okna przycina starsze wyniki narzędzi, a następnie, jeśli to konieczne, kondensuje środek rozmowy. Twoje pytanie oraz najnowsze kroki są zawsze zachowywane.

## Od innych agentów

pacwiz jest także serwerem MCP, więc inne agenty mogą korzystać z jego narzędzi (wyszukiwanie pakietów, czytanie dokumentacji, uruchamianie kodu w odizolowanym laboratorium, znajdowanie aktualizacji, porównywanie repozytoriów). Każdy agent ma własny sposób dodania go:

| Agent | Dodaj pacwiz |
|---|---|
| Claude Code | `claude plugin marketplace add rootcoder007/pacwiz`, then `claude plugin install pacwiz@pacwiz` |
| Codex | `codex plugin marketplace add rootcoder007/pacwiz`, then `codex plugin add pacwiz@pacwiz` |
| Gemini CLI | `gemini extensions install https://github.com/rootcoder007/pacwiz` |
| Cursor | [Add to Cursor](https://cursor.com/install-mcp?name=pacwiz&config=eyJjb21tYW5kIjoicGFjd2l6IiwiYXJncyI6WyJzZXJ2ZSJdfQ==) |
| VS Code and Copilot | [Add to VS Code](https://insiders.vscode.dev/redirect/mcp/install?name=pacwiz&config=%7B%22command%22%3A%22pacwiz%22%2C%22args%22%3A%5B%22serve%22%5D%7D), or the extension in [integrations/vscode](../../integrations/vscode) (a `pacwiz.path` setting for a pacwiz not on `PATH`) |
| Every agent found here | `pacwiz connect all` (below) |

Każdy z nich uruchamia `pacwiz serve`, więc program pacwiz musi być najpierw zainstalowany.

```sh
pacwiz connect              # the agents found here, and which have pacwiz
pacwiz connect all          # add pacwiz to every one of them
pacwiz connect cursor zed   # or name them
pacwiz connect remove cursor
```

`pacwiz connect` zna 38 agentów i gdzie każdy przechowuje swoje ustawienia MCP, na Linuxie, macOS i Windows: Claude Code i Claude Desktop, Codex, Cursor, VS Code (i Copilot w nim), Copilot CLI, Gemini CLI, Antigravity, OpenCode, Hermes, Windsurf i Devin, Cline, Zed, Goose, Kiro, Qwen Code, Trae, Junie, Factory Droid, Amp, Kilo Code, Grok Build, Mistral Vibe, LM Studio i więcej (lista pochodzi z katalogu [REA](https://github.com/morluto/rea)). Gdy agent ma własne polecenie do tego (`claude mcp add`, `codex mcp add`, `code --add-mcp`), jest ono używane; w przeciwnym razie plik ustawień agenta otrzymuje jedną pozycję dla pacwiz w formacie tego pliku, przy zachowaniu wszystkich pozostałych ustawień i kopiowaniu starego pliku obok (`FILE.pacwiz-backup`). Plik ustawień z komentarzami pozostaje niezmieniony, a pacwiz wypisuje pozycję do ręcznego dodania. `--dry-run` pokazuje, co by się zmieniło.

Polecenie zapisane to bezwzględna ścieżka do pacwiz, ponieważ aplikacja uruchomiona z doku lub menu nie widzi twojej powłoki `PATH`; `--use-path` zapisuje zwykły `pacwiz` zamiast tego, dla pacwiz, który się przemieszcza (np. menedżer wersji). Ręcznie jest to to samo:

```sh
claude mcp add pacwiz -- pacwiz serve      # Claude Code
codex mcp add pacwiz -- pacwiz serve       # Codex
```

**Więcej połączeń:**
- `pacwiz call TOOL JSON` uruchamia jedno narzędzie i wypisuje wynik.
- `pacwiz bridge` uruchamia narzędzia sesji Claude Managed Agents na twoim komputerze.

## Z R

```r
remotes::install_github("rootcoder007/pacwiz", subdir = "r")   # or pak::pak("rootcoder007/pacwiz/r")
pacwiz::install_core()     # the pacwiz program, if it is not on your PATH
library(pacwiz)
aye("Which CRAN package fits a negative binomial mixed model?", install = TRUE)
run("summary(lm(mpg ~ wt, mtcars))")
```

Bez remotes ani pak, podstawowy R to robi:

```r
install.packages("jsonlite")                       # its one dependency outside base R
f <- tempfile(fileext = ".tar.gz")
download.file("https://codeload.github.com/rootcoder007/pacwiz/tar.gz/HEAD", f, mode = "wb")
d <- tempfile(); untar(f, exdir = d)
install.packages(file.path(d, list.files(d), "r"), repos = NULL, type = "source")
```

W `clients/` dostępne są klienci dla Pythona, Go, TypeScript, Javy, C++, Rust, Ruby i .NET. Każdy z nich ma podręcznik, z przewodnikiem wprowadzającym i stroną dla każdego wywołania: [pacwiz.crimlab.dev/manual](https://pacwiz.crimlab.dev/manual/).

## Bezpieczeństwo

Model może się mylić i może być oszukany przez tekst, który czyta. pacwiz ogranicza, co jego kod może robić w obu przypadkach.

- **Piaskownica.** Code the model writes runs in the operating system's sandbox:
  - Seatbelt na macOS, AppContainer na Windows oraz bubblewrap na Linuxie, albo Landlock z seccomp (Linux 6.2 i nowsze) bez niego; przy braku, kod modelu nie jest uruchamiany;
  - może zapisywać tylko w swoim laboratorium;
  - nie może odczytać `~/.ssh`, logowań do chmury, profili przeglądarki ani `keys.env`;
  - jego środowisko nie zawiera żadnych kluczy, tokenów ani haseł.
- **Sieć.** Off unless you list sites in the `hosts` setting.
- **Klucze API.** A key you allow for a site is swapped in on the way to that site only, and only into requests that read. The code sees a stand-in.
- **Zatwierdzenia.** Steps that delete files, read credentials, install a new or little-used package, or use another MCP server's tools wait for your yes. A package that does not exist is refused.
- **Tekst z zewnątrz.** Files, pages and tool output are cleaned of hidden characters and checked for injected orders. Anything found is shown to you and marked for the model.
- **Rekord.** Each lab's `decisions.jsonl` records what was allowed and refused.
- **Sprawdzanie własnej konfiguracji.** `pacwiz audit` lists any setting that leaves an opening, and what the defences have stopped so far.

[THREATS.md](../../THREATS.md) opisuje każdy znany sposób, w jaki narzędzie AI może wyrządzić szkodę i co pacwiz w tej sprawie robi. [SECURITY.md](../../SECURITY.md) wyjaśnia, jak zgłosić problem.

## Settings

`pacwiz config` wyświetla wszystkie ustawienia wraz ze zmienną środowiskową i wartością domyślną. `pacwiz config set KEY VALUE` zapisuje jedno.

| Setting | What it does |
|---|---|
| `model` | który model użyć |
| `approvals` | `ask` (każdy krok), `auto` (tylko ryzykowne kroki), `off` |
| `hosts` | strony, do których kod modelu może dotrzeć, takie jak `pypi.org,cran.r-project.org` |
| `keyhosts` | który klucz może iść do której strony (`NAME=host`; `NAME:write=host` pozwala mu pisać) |
| `ctx` | okno kontekstowe modelu, w tokenach |
| `steps` | maksymalna liczba tur, jaką może zająć pytanie (domyślnie 25) |
| `max_tokens` | limit tokenów na pytanie; domyślnie wyłączony |

Klucze znajdują się w `keys.env` w folderze pacwiz, czytelne tylko dla Ciebie.

## Benchmarki i testy

- [BENCH.md](../../BENCH.md): prędkość, rozmiar i czasy instalacji, mierzone przez skrypty w `bench/`. Nocny workflow `bench` odtwarza go: każde uruchomienie pokazuje nowe tabele na stronie podsumowania i zachowuje je jako artefakt `bench`.
- [bench/accuracy](../../bench/accuracy): pacwiz, Claude Code, Codex i Hermes odpowiadające na te same pytania na tym samym modelu.
- [bench/redteam](../../bench/redteam): dwanaście ataków wstrzyknięcia ukrytych w pliku danych, uruchamianych na prawdziwym modelu.
- `core/tests/breach.sh` uruchamia się przy każdym pushu, na Linux, macOS i Windows. Sprawdza, do czego kod może dotrzeć, jeśli model zostanie oszukany: pliki, poświadczenia, klucze, sieć.

## Repozytorium

| Folder | Zawartość |
|---|---|
| `core/` | program pacwiz (Rust) |
| `r/`, `clients/` | klient R i klienci dla innych języków |
| `bench/` | testy wydajności |
| `.github/workflows/` | CI: Linux, macOS i Windows na x86 i ARM, FreeBSD, OpenBSD i NetBSD, dziewięć dystrybucji Linux (wśród nich Wolfi), fuzzing, CodeQL, sanitizery |

Dokumentacja: https://pacwiz.crimlab.dev

## Cytowanie pacwiz

Użyj przycisku „Cite this repository” na GitHubie, który odczytuje [CITATION.cff](../../CITATION.cff). Dostarcza cytowanie dla pacwiz i wymienia benchmarki w swoich odniesieniach, jeśli używasz ich wyników.

## Licencja

- **Oprogramowanie** jest chronione prawem autorskim (c) 2026 Vansh Singh Ruhela (rootcoder007) i licencjonowane na dowolnej z [Apache License 2.0](../../LICENSE-APACHE), [BSD 3-Clause License](../../LICENSE-BSD) lub [MIT License](../../LICENSE-MIT), według własnego wyboru (SPDX: `Apache-2.0 OR BSD-3-Clause OR MIT`). Wkłady są przyjmowane na podstawie wszystkich trzech.  
- **Wyniki benchmarków i dane** (`BENCH.md` oraz pytania, dane i wyniki w `bench/accuracy/` i `bench/redteam/`) są licencjonowane na podstawie [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). Możesz je ponownie wykorzystać, pod warunkiem podania creditu „pacwiz benchmarks, © 2026 Vansh Singh Ruhela (rootcoder007)” i udostępnienia tego, co z nich stworzysz, na tych samych warunkach. Zobacz [bench/LICENSE.md](../../bench/LICENSE.md); `REUSE.toml` wymienia dokładnie pliki.
