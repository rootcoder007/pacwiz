<!-- languages -->
<div align="center">

<sub>[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · **മലയാളം** · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md) · [Български](README_bg.md)</sub>

</div>
<!-- /languages -->

> മലയാളം: translated from [README.md](../../README.md) by a model (gpt-oss:120b-cloud) and checked by [translate.py](translate.py); README.md is the reference. <!-- source 0c50c7e5736aa0c9 -->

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

pacwiz ഏഴ് ഭാഷകളുടെ പാക്കേജുകൾ ഇൻസ്റ്റാൾ ചെയ്യുകയും അപ്ഡേറ്റ് ചെയ്യുകയും ചെയ്യുന്നു, നിങ്ങളുടെ git റിപ്പോസിറ്ററികളുടെ പകർപ്പുകൾ ട്രാക്ക് ചെയ്യുന്നു, കൂടാതെ നിങ്ങൾ അതിന് ഒരു മോഡൽ നൽകുകയാണെങ്കിൽ, സാൻഡ്ബോക്സിൽ കോഡ് പ്രവർത്തിപ്പിച്ച് ഗവേഷണ ചോദ്യങ്ങൾക്ക് ഉത്തരം നൽകുന്നു.

പാക്കേജ് മാനേജർ സ്വതന്ത്രമായി പ്രവർത്തിക്കുന്നു, AI ഇല്ലാതെ. ഒരു മോഡൽ ഉപയോഗിച്ച്, നിങ്ങൾ അതിനെ ലളിതമായ വാക്കുകളിൽ ചോദിക്കാം: ഈ പാക്കേജുകൾ ഇൻസ്റ്റാൾ ചെയ്യുക, എന്താണ് പഴയതെന്ന്, ഈ മാനേജറുകൾ അപ്ഡേറ്റ് ചെയ്യുക.

## റിപ്പോസിറ്ററി വ്യാപനം, pacwiz അതിനെക്കുറിച്ച് ചെയ്യുന്നതെന്ത്

കോഡിംഗ് ഏജന്റുകൾ സ്വതന്ത്രമായി ക്ലോൺ ചെയ്യുകയും, പകർത്തുകയും, വർക്ക്‌ട്രീസ് ചേർക്കുകയും ചെയ്യുന്നു, അതേ പ്രോജക്റ്റ് പല ഫോൾഡറുകളിലും നിരവധി മെഷീനുകളിലും അവസാനിക്കുന്നു. pacwiz വികസിപ്പിച്ചിരിക്കുന്ന മെഷീനിൽ, `pacwiz repos` കണ്ടെത്തി, 2026-12-09 ന്:

| | |
|---|---|
| പ്രോജക്റ്റുകൾ | 49 |
| അവയുടെ പകർപ്പുകൾ (ക്ലോണുകൾ, പകർത്തിയ ഫോൾഡറുകൾ, വർക്ക്‌ട്രീസ്) | 258 |
| വർക്ക്‌ട്രീസ് | 151 |
| ഒരു പ്രോജക്റ്റിന്റെ ഏറ്റവും കൂടുതൽ പകർപ്പുകൾ | 60 |
| ഒരിക്കലും പുഷ് ചെയ്യാത്ത കമ്മിറ്റുകൾ ഉള്ള പകർപ്പുകൾ | 104 |
| അവരുടെ റിമോട്ട് പിന്നിൽ ഉള്ള പകർപ്പുകൾ | 128 |
| പ്രധാനതിൽ ഇല്ലാത്ത ഒന്നുമില്ലാത്ത സ്പെയർ പകർപ്പുകൾ | 83 |

പിന്നിൽ ഉള്ള ഒരു പകർപ്പിൽ ചെയ്ത ജോലി, പുഷ് ചെയ്യുമ്പോൾ GitHub‑ലുള്ള നിലവിലെ ജോലിയെ തിരിച്ചു മാറ്റാം; സ്പെയർ പകർപ്പിൽ വിട്ടു പോകുന്ന ജോലി എളുപ്പത്തിൽ നഷ്ടമാകാം. pacwiz ഇത് കൈവശം വെയ്ക്കുന്നു:

- `pacwiz repos` ഓരോ പകർപ്പും അതിന്റെ ആദ്യ കമ്മിറ്റിന്റെ അടിസ്ഥാനത്തിൽ ഗ്രൂപ്പ് ചെയ്യുന്നു, പ്രധാനതിനെ പേരിടുന്നു, ഓരോന്നും നിലവിലെ, പിന്നിൽ, അപുഷ് ചെയ്ത കമ്മിറ്റുകൾ അല്ലെങ്കിൽ മാറ്റം വരുത്തിയ ഫയലുകൾ ഉള്ളതോ, സ്പെയർ ആണോ എന്ന് പറയുന്നു.
- `pacwiz repos check --push` അപകടകരമായ പകർപ്പിൽ നിന്ന് പുഷ് ചെയ്യാൻ ശ്രമിക്കുമ്പോൾ 1 എന്ന എക്സിറ്റ് കോഡ് നൽകുന്നു, കൂടാതെ `pacwiz repos guard` ആ പരിശോധനയെ പ്രീ‑പുഷ് ഹുക്കായി ഇൻസ്റ്റാൾ ചെയ്യുന്നു; `pacwiz repos check hook` Claude Code ഹുക്കിനും അതേ രീതിയിലാണ്, അതിനാൽ ഏജന്റ് പഴയ പകർപ്പിൽ നിന്ന് പുഷ് ചെയ്യുന്നതിന് മുമ്പ് നിർത്തപ്പെടുന്നു.
- `pacwiz repos sync --apply` പ്രധാന പകർപ്പുകൾ ഫാസ്റ്റ്‑ഫോർവേഡ് ചെയ്യുന്നു; `pacwiz repos tidy --apply` സ്പെയർ പകർപ്പുകൾ ഒരു അടിത്തറയിലേക്ക് മാറ്റി, ഒരിക്കലും ഡിലീറ്റ് ചെയ്യില്ല.
- `pacwiz repos --on machine1,machine2` ഇത് മെഷീനുകൾക്കിടയിൽ, SSH വഴി, ഒരേപോലെ ചെയ്യുന്നു.
- മോഡലിന് ഇത് `repos` ഉപകരണമെന്ന നിലയിൽ ഉണ്ട്, ഏത് ഫോൾഡർ യഥാർത്ഥ റിപ്പോസിറ്ററിയാണെന്ന് ഉറപ്പില്ലാത്തപ്പോൾ കമ്മിറ്റ് ചെയ്യുന്നതോ പുഷ് ചെയ്യുന്നതോ മുമ്പ് ഇത് വിളിക്കുന്നു.

## ഉപയോഗങ്ങൾ

- **ഒരേ സമയം നിരവധി ഭാഷകളിൽ ഒരു പ്രോജക്റ്റ് സജ്ജമാക്കുക.** `pacwiz add fixest pypi:polars npm:typescript` ഓരോ പാക്കേജും അതിന്റെ ഭാഷ പ്രതീക്ഷിക്കുന്ന സ്ഥലത്ത്, അതിന്റെ ആശ്രിതങ്ങളോടുകൂടി ഇൻസ്റ്റാൾ ചെയ്യുന്നു. ഇതിനകം ഉള്ള, പക്ഷേ ഏറ്റവും പുതിയ റിലീസിനേക്കാൾ പഴയതായ (CRAN, r-universe, GitHub, PyPI, npm, crates.io, Go, RubyGems) ഒരു പാക്കേജ് അതിന്റെ ഏറ്റവും പുതിയ പതിപ്പിലേക്ക് അപ്ഡേറ്റ് ചെയ്യപ്പെടുന്നു, കൂടാതെ pacwiz അത് പറയുന്നു, എന്തെങ്കിലും ഇൻസ്റ്റാൾ ചെയ്തതിനാൽ പഴയ കോപ്പി നിലനിർത്തപ്പെടുന്നതിന് പകരം. അവരുടെ പുതിയ റിലീസ് (R, Python) ഉള്ള ആശ്രിതങ്ങളും പട്ടികപ്പെടുത്തുകയും ഓഫർ ചെയ്യുകയും ചെയ്യുന്നു; `pacwiz add --deps` ചോദിക്കാതെ അവയെ അപ്ഡേറ്റ് ചെയ്യുന്നു.
- **ഒരു മുഴുവൻ മെഷീൻ അപ്‌ഡേറ്റുചെയ്യുക.** `pacwiz up` 24 പാക്കേജ് മാനേജറുകൾക്ക് (Homebrew, apt, apk, npm, uv, cargo, R, winget, Scoop എന്നിവ ഉൾപ്പെടെ) എന്താണ് പഴയതെന്ന് ചോദിക്കുന്നു, കൂടാതെ ഏതെങ്കിലും മാനേജർ ട്രാക്ക് ചെയ്യാത്ത git ക്ലോണുകളും GitHub ഇൻസ്റ്റാളുകളും പരിശോധിക്കുന്നു. `pacwiz up --apply` അവയെ അപ്ഡേറ്റ് ചെയ്യുന്നു.
- **റിപ്പോസിറ്ററിയുടെ തെറ്റായ കോപ്പിയിൽ നിന്ന് പ്രവർത്തിക്കുന്നത് നിർത്തുക.** ഒരേ പ്രോജക്റ്റ് പല സ്ഥലങ്ങളിലും ക്ലോൺ ചെയ്തിട്ടുണ്ടെങ്കിൽ, `pacwiz repos` ഏത് കോപ്പി നിലവിലുണ്ടെന്ന്, ഏത് പിന്നിലാണെന്ന്, അല്ലെങ്കിൽ പുഷ് ചെയ്യാത്ത പ്രവർത്തനം ഉള്ളതെന്ന് പറയുന്നു. `pacwiz repos guard` പഴയ കോപ്പിയിൽ നിന്ന് പുഷ് ചെയ്യുന്നത് തടയുന്ന ഒരു പരിശോധന ചേർക്കുന്നു. `pacwiz repos --on machine1,machine2` ssh വഴി പല മെഷീനുകളിലുമുള്ള കോപ്പികളെ താരതമ്യം ചെയ്ത് ഏത് മെഷീനിൽ ഏറ്റവും പുതിയതാണെന്ന് പറയുന്നു.
- **യഥാർത്ഥ കോഡോടെ ഒരു സ്ഥിതിവിവരവാദം പരിശോധിക്കുക.** `pacwiz aye "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"` മോഡൽ ഇരുവരെയും പ്രവർത്തിപ്പിച്ച്, സംഖ്യകളും അവ സൃഷ്ടിച്ച കോഡും ഉൾപ്പെടുത്തി ഉത്തരം നൽകുന്നു. ഓരോ ഘട്ടവും സംരക്ഷിക്കപ്പെടുന്നു, കൂടാതെ `pacwiz replay` പാക്കേജ് അപ്ഡേറ്റിന് ശേഷം അത് വീണ്ടും പ്രവർത്തിപ്പിച്ച് എന്താണ് മാറിയതെന്ന് കാണിക്കുന്നു.
- **ഉത്തരം മാത്രമല്ല, അവലോകകനു പരിസ്ഥിതിയും കൈമാറുക.** `pacwiz export LAB` ഒരു ചോദ്യത്തിന്റെ ഓരോ ഘട്ടവും ഏത് പതിപ്പുകളിൽ (`renv.lock`, `requirements.txt`, `package.json`) ലോഡ് ചെയ്തുവെന്ന്, ഘട്ടങ്ങളേയും, `run.sh`, കൂടാതെ Dockerfile-യും രേഖപ്പെടുത്തുന്നു, അതിനാൽ ഫലം pacwiz ഇല്ലാതെ വീണ്ടും നിർമ്മിച്ച് പ്രവർത്തിപ്പിക്കാം.
- **മോഡലിന് നിങ്ങളുടെ മെഷീൻ കൈമാറാതെ ഒരു ഡാറ്റാ ഫയൽ വിശകലനം ചെയ്യുക.** `pacwiz aye --data survey.csv "..."` മോഡലിന്റെ കോഡ് ഒരു സാൻഡ്ബോക്സിൽ പ്രവർത്തിപ്പിക്കുന്നു: അത് തന്റെ ലാബിലേക്ക് മാത്രം എഴുതുന്നു, നിങ്ങളുടെ ക്രെഡൻഷ്യലുകൾ വായിക്കാൻ കഴിയില്ല, നിങ്ങൾ അനുവദിക്കാത്ത ഏതെങ്കിലും വെബ്സൈറ്റിലേക്ക് എത്തില്ല.
- **പ്രസിദ്ധീകരിക്കുന്നതിന് മുമ്പ് ഒരു പേരിന്റെ ലഭ്യത പരിശോധിക്കുക.** `pacwiz name mylib` ഒരേസമയം 33 രജിസ്ട്രികളും വിതരണങ്ങളും (crates.io, PyPI, npm, CRAN, Bioconductor, Maven Central, conda-forge, Homebrew, Debian, Fedora, Arch, AUR, Nixpkgs, Docker Hub, GitHub എന്നിവ) ചോദിച്ച്, പേരിന്റെ ഉപയോഗം എവിടെയാണെന്ന്, എവിടെയാണു ലഭ്യമെന്ന് പറയുന്നു. ഉത്തരം നൽകാത്ത രജിസ്ട്രി അതുപോലെ റിപ്പോർട്ട് ചെയ്യപ്പെടും, ഒരിക്കലും ലഭ്യമെന്നു പറയില്ല.
- **ഏതെങ്കിലും ഡാറ്റാബേസ് വായിക്കുക.** `pacwiz db TARGET` SQLite, PostgreSQL, MySQL, MariaDB, SQL Server, Oracle, ClickHouse, MongoDB, Redis, DuckDB, Parquet/CSV/JSON ഫയലുകൾ, ArcticDB എന്നിവയുടെ പട്ടിക, വിവരണം, ക്വെറികൾ എന്നിവ ഓരോന്നും സ്വന്തം ഡ്രൈവർ വഴി, റീഡ്‑ഒൺലി, സാൻഡ്ബോക്സിൽ നടത്തുന്നു; മോഡൽ db ഉപകരണത്തോടു സമാനമായ വിവരങ്ങൾ ലഭിക്കുന്നു. ഡ്രൈവർ ഇൻസ്റ്റാൾ ചെയ്യാൻ കഴിയാത്തിടത്ത് DuckDB PostgreSQL, MySQL എന്നിവയുടെ സ്ഥാനത്ത് പ്രവർത്തിക്കുന്നു.
- **നിങ്ങളുടെ എഡിറ്ററിൽ നിന്ന് ഉപയോഗിക്കുക.** `pacwiz editor install nvim` Neovim‑ലേക്ക് :Pacwiz (തിരഞ്ഞെടുപ്പോടെ ചോദിക്കുക), :PacwizRun (സാൻഡ്ബോക്സ്ഡ് ലാബിലെ ബഫർ) കൂടാതെ റിപ്പോർട്ടുകൾ ചേർക്കുന്നു; `pacwiz editor install obsidian VAULT` Obsidian നോട്ടിന് pacwiz‑നെ ചോദിക്കാനും അതിന്റെ കോഡ് ബ്ലോക്കുകൾ പ്രവർത്തിപ്പിക്കാനും, ഉത്തരങ്ങൾ നോട്ടിൽ സംരക്ഷിക്കാനും അനുവദിക്കുന്നു.
- **നിങ്ങൾ ഷിപ്പ് ചെയ്യുന്നതിന് മുമ്പ് അറിയപ്പെടുന്ന ദുര്ബലതകൾ പരിഹരിക്കുക.** `pacwiz vulns` എല്ലാ ആശ്രിതങ്ങളെയും (Rust, npm, R, Python, Ruby, .NET, Go) OSV.dev‑നോട് താരതമ്യം ചെയ്യുന്നു: ലോക്ക്ഫയലുകൾ (Cargo.lock, package-lock.json, requirements ഫയലുകൾ, Gemfile.lock, packages.lock.json, go.sum, renv.lock) ഫോൾഡറിലും അതിന്റെ ഉപഫോൾഡറുകളിലും എന്താണ് പിന്‍‌വലിക്കുന്നത്, ഈ മെഷീനിൽ നിലവിൽ ഇൻസ്റ്റാൾ ചെയ്തിരിക്കുന്നതല്ല. OSV.dev GitHub‑ന്റെ ഉപദേശങ്ങൾ, NVD‑യുടെ CVE‑കൾ, ഓരോ ഇക്കോസിസ്റ്റം സ്വന്തമായ ഡാറ്റാബേസ് എന്നിവ ശേഖരിക്കുന്നു; ഓരോ കണ്ടെത്തലും അതിന്റെ CVE, ഗുരുത്വം, CWE, ആക്രമിക്കാരന് കോഡ് പ്രവർത്തിപ്പിക്കാൻ അനുവദിക്കുന്നുണ്ടോ (RCE), അതിനെ പരിഹരിക്കുന്ന പതിപ്പ് എന്നിവയോടുകൂടി വരുന്നു. `pacwiz vulns --fix` ആ പതിപ്പുകൾ പ്രോജക്റ്റിന്റെ സ്വന്തം ഉപകരണങ്ങളിലൂടെ (പ്രോജക്റ്റിന്റെ പരിസ്ഥിതിയിൽ, നിങ്ങളുടെ സിസ്റ്റത്തിൽ ഒരിക്കലും ഇല്ല) ഇൻസ്റ്റാൾ ചെയ്യുകയും, ഒന്നും ബാക്കി ഇല്ലാത്തവരെ വരെ വീണ്ടും പരിശോധിക്കുകയും ചെയ്യുന്നു. ഒന്നും ബാക്കി ഉണ്ടെങ്കിൽ അത് നോൺ‑സീറോ എക്സിറ്റ് കോഡ് നൽകുന്നു, അതിനാൽ CI അതിനെ ഗേറ്റ് ചെയ്യാം; മോഡലിന് അത് ദുര്ബലതാ ഉപകരണമെന്നു ലഭിക്കുന്നു. `pacwiz vulns --code` നിങ്ങളുടെ സ്വന്തം കോഡ് വായിക്കുന്നു, ഒമ്പത് ഭാഷകളുടെ Semgrep സുരക്ഷാ നിയമങ്ങളും R, Python, Go കോഡ് C ക്രിപ്റ്റോ ലൈബ്രറി (അപരിശോധിത കീയും ബഫർ നീളവും, rmorie‑യിൽ കണ്ടെത്തിയ ദോഷം) ചുറ്റി ചുറ്റുന്ന pacwiz നിയമങ്ങളും ഉപയോഗിച്ച്; Semgrep കോഡ് വായിക്കുന്നു, അതിനെ പ്രവർത്തിപ്പിക്കില്ല, pacwiz അതിനെ ഹാഷ്‑ലോക്ക്ഡ് ലിസ്റ്റിൽ നിന്ന് സ്വന്തം ഫോൾഡറിലേക്ക് ഇൻസ്റ്റാൾ ചെയ്യുന്നു. അറിയപ്പെടുന്നത് പ്രസിദ്ധീകരിച്ചതാണ്: ആരും റിപ്പോർട്ട് ചെയ്യാത്ത ഒരു ദോഷം ഏതെങ്കിലും ഡാറ്റാബേസിലും ഇല്ല.
- **rOpenSci, CRAN അവലോകകർ ചെയ്യുന്നതുപോലെ ഒരു R പാക്കേജ് അവലോകനം ചെയ്യുക.** `pacwiz review` goodpractice (R CMD check, ടെസ്റ്റ് കവറേജ് ലൈനു ലൈനായി, സങ്കീർണ്ണത, lintr‑ന്റെ ലിന്ററുകൾ, സ്പെല്ലിംഗ്, അതിന്റെ ഉപദേശങ്ങൾ) പ്രവർത്തിപ്പിക്കുകയും, rOpenSci‑യുടെ സ്ഥിതിവിവര സോഫ്റ്റ്വെയർ സ്റ്റാൻഡേർഡുകൾ (`@srrstats` ടാഗുകൾ) കീഴിലുള്ള ഒരു പാക്കേജിനായി srr എല്ലാ സ്റ്റാൻഡേർഡുകളും നിറവേറ്റുന്നുണ്ടോ എന്ന് പരിശോധിക്കുകയും ചെയ്യുന്നു. ഉപകരണങ്ങളും പാക്കേജിന്റെ ആശ്രിതങ്ങളും pacwiz‑ന്റെ സ്വന്തം ലൈബ്രറിയിലേക്ക്, നിലവിലെ പതിപ്പുകളിൽ, നിങ്ങളുടെതിലേക്ക് ഒരിക്കലും പോകാതെ. എന്തെങ്കിലും പരിഹരിക്കേണ്ടതുണ്ടെങ്കിൽ അത് നോൺ‑സീറോ എക്സിറ്റ് കോഡ് നൽകുന്നു, അതിനാൽ CI അതിനെ ഗേറ്റ് ചെയ്യാം. പാക്കേജിന്റെ സ്വന്തം ടെസ്റ്റുകളും ഉദാഹരണങ്ങളും നിങ്ങൾ പോലെ പ്രവർത്തിക്കുന്നു: ഇത് നിങ്ങളുടെ സ്വന്തം പാക്കേജുകൾക്കാണ്, അതിനാൽ മോഡൽ അത് വിളിക്കാൻ കഴിയുന്ന ഉപകരണമല്ല.
- **നിങ്ങൾ ആശ്രയിക്കുന്ന ലൈസൻസുകൾ പരിശോധിക്കുക.** `pacwiz license` ഓരോ ആശ്രിതവും (Rust, npm, R, Python) ഏത് ലൈസൻസിന്റെ കീഴിലാണ് എന്ന് വായിച്ച്, നിങ്ങളുടെ ലൈസൻസിനോട് പൊരുത്തപ്പെടുന്നതെന്താണെന്ന്, മുഴുവൻ പ്രോഗ്രാമിനെ GPL കീഴിലേക്ക് കൊണ്ടുവരുന്നതെന്താണെന്ന്, സംഘർഷം സൃഷ്ടിക്കുന്നതെന്താണെന്ന്, നിങ്ങൾക്ക് സ്വീകരിക്കാവുന്ന ലൈസൻസുകൾ എന്താണെന്ന് പറയുന്നു; `pacwiz license Apache-2.0 in GPL-2.0-only` ഒരു ചോദ്യത്തിന് ഉത്തരം നൽകുന്നു. സംഘർഷം ഉണ്ടായാൽ നോൺ‑സീറോ എക്സിറ്റ് നൽകുന്നു, അതിനാൽ CI അതിനെ ഗേറ്റ് ചെയ്യാം. ഇത് ലൈസൻസ് പേരുകൾ വായിക്കുന്നു, ടെക്സ്റ്റുകൾ അല്ല: ഇത് ചോദ്യങ്ങൾ കണ്ടെത്തുന്നു, നിയമോപദേശം അല്ല.
- **മറ്റു ഏജന്റുകൾക്ക് അതേ ഉപകരണങ്ങൾ സുരക്ഷിതമായി നൽകുക.** `pacwiz serve` pacwiz‑ന്റെ ഉപകരണങ്ങൾ Claude Code, Codex, Cursor, ഏതെങ്കിലും MCP ക്ലയന്റുകൾക്ക് അതേ സാൻഡ്ബോക്സും പുറം ടെക്സ്റ്റിനുള്ള അതേ പരിശോധനകളും നൽകി നൽകുന്നു. മറുവശത്ത്, `pacwiz mcp add rea` pacwiz‑ന്റെ മോഡൽ [REA](https://github.com/morluto/rea)'s reverse‑engineering tools, കൂടാതെ `pacwiz mcp add sculta` [Sculta](https://github.com/wrong-nebula/sculta)'s 3D മോഡലിംഗ്] നൽകുന്നു; ഏതെങ്കിലും MCP സെർവർ അതേ രീതിയിൽ ചേർക്കാം.

## Requirements

| | |
|---|---|
| **സിസ്റ്റങ്ങൾ** | Linux (x86_64, aarch64; glibc അല്ലെങ്കിൽ musl), macOS (Apple silicon, Intel), Windows (x86_64, arm64): തയ്യാറായ ബിൽഡുകൾ. FreeBSD, OpenBSD, NetBSD: ഇൻസ്റ്റാളർ വഴി സോഴ്സിൽ നിന്ന് നിർമ്മിച്ചവ (CI ബിൽഡുകളും മൂന്ന് സിസ്റ്റങ്ങളും ടെസ്റ്റ് ചെയ്യുന്നു). |
| **സാൻഡ്ബോക്സ്** | macOS (Seatbelt), Windows (AppContainer) അല്ലെങ്കിൽ Linux 6.2യും അതിനുശേഷവും (Landlock, seccomp) എന്നിവയിൽ ഇൻസ്റ്റാൾ ചെയ്യേണ്ടതില്ല. Linux-ൽ, pacwiz bubblewrap ഉപയോഗിക്കുന്നു, അത് ഇൻസ്റ്റാൾ ചെയ്തിരിക്കുമ്പോൾ, നിങ്ങളുടെ `hosts` ക്രമീകരണത്തിലെ സൈറ്റുകൾക്ക് മോഡൽ കോഡ് എത്താൻ അതു ആവശ്യമാണ്, അല്ലെങ്കിൽ പഴയ കേർണലിൽ. പ്രവർത്തനക്ഷമമായ സാൻഡ്ബോക്സ് ഇല്ലാതെ, മോഡൽ കോഡ് പ്രവർത്തിക്കില്ല (`PACWIZ_SANDBOX=off` അത് ഒന്നുമില്ലാതെ പ്രവർത്തിപ്പിക്കുന്നു). Windows-ൽ, അനുവദിച്ച സൈറ്റുകൾ എത്താൻ ഒരു തവണ ലൂപ്പ്ബാക്ക് ഒഴിവാക്കൽ ആവശ്യമാണ്, അത് അഡ്മിനിസ്ട്രേറ്റർ ആവശ്യപ്പെടുന്നു. `pacwiz sandbox install` ഒരു ശക്തമായ Windows സാൻഡ്ബോക്സ് തിരഞ്ഞെടുക്കുന്നു, Claude Code-ന്റെ: അത് ഒരു തവണ അഡ്മിനിസ്ട്രേറ്റർ അവകാശങ്ങൾ ചോദിക്കുന്നു, കാണുക [സാൻഡ്ബോക്സ്](../../README.md#the-sandbox-on-windows). |
| **ഒരു മോഡൽ** (ചോദ്യങ്ങൾക്ക് മാത്രം) | Ollama, നിങ്ങളുടെ മെഷീനിൽ അല്ലെങ്കിൽ മറ്റൊന്നിൽ; അല്ലെങ്കിൽ Anthropic, OpenAI, Google Gemini, DeepSeek, xAI Grok, Meta Muse, Amazon Bedrock (Amazon-ന്റെ open-weight Ergo) അല്ലെങ്കിൽ OpenRouter എന്നിവയ്ക്കുള്ള API കീ; അല്ലെങ്കിൽ Claude Code. പാക്കേജ് മാനേജർ, `repos`, `name`, `license`, `vulns`, `db` എന്നിവക്ക് ഒന്നും ആവശ്യമില്ല. |
| **ഭാഷകൾ** (നിങ്ങൾ ഉപയോഗിക്കുന്നവ മാത്രം) | R 4.1+; Python 3.9+ (uv ഇൻസ്റ്റാളുകൾ വേഗത്തിൽ ചെയ്യുന്നു); Node.js 22.6+ (TypeScript 22.6 മുതൽ സ്വാഭാവികമായി പ്രവർത്തിക്കുന്നു); Go; Rust; Java (ഒരു JDK, പ്രോക്സി ഏജന്റിനായി); Ruby. `git` for `pacwiz repos`, `ssh` for `--on`. |
| **ക്ലയന്റുകൾ** | R 4.1+, Python 3.9+, Node.js 22.6+, Go 1.26+, Java 11+, C++17, Rust 1.80+, Ruby 3.1+, .NET 8+, ഓരോന്നും `PATH`-ൽ pacwiz പ്രോഗ്രാമോടെ. |
| **സോഴ്സിൽ നിന്ന് നിർമ്മിക്കൽ** | Rust 1.89+ (`cargo`), കൂടാതെ `git` അല്ലെങ്കിൽ ഒരു ഡൗൺലോഡ് ടൂൾ. |

`pacwiz doctor` നിങ്ങളുടെ മെഷീനിൽ കണ്ടെത്തിയത് എന്തെന്ന് പറയുന്നു.

## ഇൻസ്റ്റാൾ

macOSയും Linuxയും:

```sh
curl -fsSL https://pacwiz.crimlab.dev/install.sh | sh
```

curl ഇല്ലേ? അതേ wget (busybox‑ന്റെതും പ്രവർത്തിക്കും) ഉപയോഗിച്ച്, ഇൻസ്റ്റാളർ പിന്നീട് wget ഉപയോഗിച്ച് ഡൗൺലോഡ് ചെയ്യുന്നു:

```sh
wget -qO- https://pacwiz.crimlab.dev/install.sh | sh
```

Windows (PowerShell):

```powershell
irm https://pacwiz.crimlab.dev/install.ps1 | iex
```

`cmd`‑ൽ നിന്ന്, അല്ലെങ്കിൽ സ്ക്രിപ്റ്റുകൾ പൈപ്പിൽ നിന്ന് പ്രവർത്തിക്കാത്ത സാഹചര്യത്തിൽ (`curl.exe` Windows 10 മുതൽ ലഭ്യമാണ്):

```bat
curl.exe -fsSLo install.ps1 https://pacwiz.crimlab.dev/install.ps1
powershell -ExecutionPolicy Bypass -File install.ps1
```

**കൈയോടെ, ഡൗൺലോഡ് ഉപകരണം ഒന്നും ഇല്ലാതെ:** നിങ്ങളുടെ സിസ്റ്റത്തിനുള്ള ഫയൽ ഏറ്റവും പുതിയ ബിൽഡിൽ നിന്ന് (ബ്രൗസറിൽ [newest build](https://github.com/rootcoder007/pacwiz/releases/tag/dev)] (`pacwiz-linux-x86_64`, `pacwiz-macos-aarch64`, `pacwiz-windows-x86_64.exe` തുടങ്ങിയവ) ലഭിക്കുക), അതിന്റെ `.sha256` ഉപയോഗിച്ച്, അത് പരിശോധിക്കുക (`sha256sum pacwiz-linux-x86_64`, macOS‑ൽ `shasum -a 256`, Windows‑ൽ `Get-FileHash`), പ്രവർത്തനക്ഷമമാക്കുക (`chmod +x`) և നിങ്ങളുടെ `PATH`‑ലേക്ക് `pacwiz` ആയി വെക്കുക. ഓരോ ഫയലിനും `cosign verify-blob`‑ക്കായി ഒരു Sigstore ബണ്ടിൽ (`.sigstore.json`) ഉണ്ട്.

**സോഴ്‌സിൽ നിന്ന്** (Rust 1.89+): `cargo install --locked --git https://github.com/rootcoder007/pacwiz pacwiz`.

Arch Linuxയും Omarchyയും: ഒരു PKGBUILD [packaging/community/aur](../../packaging/community/aur)]‑ൽ ഉണ്ട്. CI അത് ബിൽഡ് ചെയ്യുന്നു, ഇൻസ്റ്റാൾ ചെയ്യുന്നു, ഓരോ മാറ്റത്തിലും പ്രവർത്തിപ്പിക്കുന്നു.

**ഇൻസ്റ്റാളറുകൾ എന്താണ് ചെയ്യുന്നത്.** ഓരോന്നും നിങ്ങളുടെ സിസ്റ്റത്തിനുള്ള ബിൽഡ് ഡൗൺലോഡ് ചെയ്ത്, ഇൻസ്റ്റാൾ ചെയ്യുന്നതിന് മുമ്പ് അതിന്റെ SHA‑256 പരിശോധിക്കുന്നു, കൂടാതെ [cosign](https://docs.sigstore.dev/cosign/system_config/installation/) ഇൻസ്റ്റാൾ ചെയ്തിട്ടുണ്ടെങ്കിൽ അതിന്റെ Sigstore സിഗ്നേച്ചറും (`PACWIZ_REQUIRE_SIGNATURE=1` സിഗ്നേച്ചർ ആവശ്യമായി വരുത്തുന്നു):
- macOSയും Linuxയും: `~/.local/bin`‑ലേക്ക്;
- Windows: `%LOCALAPPDATA%\pacwiz\bin`‑ലേക്ക്, അത് നിങ്ങളുടെ PATH‑ലേക്ക് ചേർക്കുന്നു.

ഇതുവരെ ഒരു റിലീസ് ലഭ്യമല്ല, അതിനാൽ അവർ പ്രധാന ബ്രാഞ്ചിന്റെ ഏറ്റവും പുതിയ ബിൽഡ് ഉപയോഗിക്കുന്നു.

**സാൻഡ്ബോക്സ് ഒന്നും ഇൻസ്റ്റാൾ ചെയ്യേണ്ടതില്ല** macOS, Windows, അല്ലെങ്കിൽ Linux 6.2 മുതൽ, pacwiz കർണലിന്റെ സ്വന്തം Landlock, seccomp ഉപയോഗിക്കുന്നു. bubblewrap‑യും ഇൻസ്റ്റാൾ ചെയ്യുക (`apt install bubblewrap`, `dnf install bubblewrap` അല്ലെങ്കിൽ `pacman -S bubblewrap`): pacwiz Linux‑ൽ ഇതിനെ മുൻഗണന നൽകുന്നു, ഇത് നിങ്ങളുടെ `hosts` സജ്ജീകരണത്തിലെ സൈറ്റുകൾക്ക് മോഡൽ കോഡ് എത്താൻ അനുവദിക്കുന്നു, പഴയ കർണലിൽ ഇത് ആവശ്യമാണ്. പ്രവർത്തനക്ഷമമായ സാൻഡ്ബോക്സ് ഇല്ലാതെ മോഡൽ കോഡ് പ്രവർത്തിക്കില്ല.

**pacwiz നിങ്ങളുടെ മെഷീനിൽ എന്ത് ഉപയോഗിക്കാമെന്ന് പരിശോധിക്കാൻ,** `pacwiz doctor` പ്രവർത്തിപ്പിക്കുക.

**അൺഇൻസ്റ്റാൾ ചെയ്യാൻ,** ബൈനറി ഡിലീറ്റ് ചെയ്യുക, നിങ്ങളുടെ ലാബുകളും സജ്ജീകരണങ്ങളും ഇല്ലാതാക്കാൻ ഫോൾഡറും ഡിലീറ്റ് ചെയ്യുക:
- macOS: `~/Library/Application Support/pacwiz`
- Linux: `~/.local/share/pacwiz`
- Windows: `%APPDATA%\pacwiz`

## ആദ്യ റിലീസിന് ശേഷം

ഇതുവരെ ഒന്നും പ്രസിദ്ധീകരിച്ചിട്ടില്ല. ഓരോ റിലീസും ഈവിടേക്ക് പോകും, ഈ റിപ്പോസിറ്ററിയിലെ റിലീസ് വർക്ക്‌ഫ്ലോകൾ (`release.yml`, `publish.yml`, അവ ഓരോ ചാനലും മുമ്പ് ഡ്രൈ-റൺ ചെയ്യുന്നു) ഉപയോഗിച്ച്:

| എവിടെ | എന്ത് | എങ്ങനെ ഇൻസ്റ്റാൾ ചെയ്യാം |
|---|---|---|
| GitHub Releases | ഓരോ സിസ്റ്റത്തിനും പ്രോഗ്രാം, SHA-256, Sigstore സിഗ്നേച്ചറുകൾ, SBOM, SLSA പ്രൊവിനൻസ് എന്നിവയോടെ | മുകളിൽ നൽകിയ ഇൻസ്റ്റാളറുകൾ |
| Homebrew | പ്രോഗ്രാം (tap `rootcoder007/pacwiz`) | `brew install rootcoder007/pacwiz/pacwiz` |
| crates.io | പ്രോഗ്രാം കൂടാതെ Rust ക്ലയന്റ് | `cargo install pacwiz`; `cargo add pacwiz-client` |
| PyPI | Python ക്ലയന്റ് | `pip install pacwiz` |
| npm | TypeScript ക്ലയന്റ് | `npm install pacwiz` |
| Go | Go ക്ലയന്റ് (tag `clients/go/vX.Y.Z`) | `go get github.com/rootcoder007/pacwiz/clients/go` |
| Maven Central | Java ക്ലയന്റ് | `io.github.rootcoder007:pacwiz` |
| RubyGems | Ruby ക്ലയന്റ് | `gem install pacwiz` |
| NuGet | .NET ക്ലയന്റ് | `dotnet add package Pacwiz` |
| r-universe, then CRAN | R ക്ലയന്റ് | `install.packages("pacwiz", repos = "https://rootcoder007.r-universe.dev")` |
| GitHub Container Registry | Wolfi ഇമേജ് | `docker run --rm ghcr.io/rootcoder007/pacwiz` |
| AUR | Arch Linux, Omarchy | `yay -S pacwiz` |
| COPR | Fedora, EPEL | `sudo dnf copr enable rootcoder007/pacwiz && sudo dnf install pacwiz` |
| openSUSE Build Service | openSUSE, Debian, Ubuntu | build.opensuse.org ലെ റിപ്പോസിറ്ററി |
| Scoop, winget | Windows (മാനിഫെസ്റ്റുകൾ `publish.yml` നിർമ്മിച്ച് റിലീസിൽ അയക്കപ്പെടുന്നു) | `scoop install pacwiz`; `winget install pacwiz` |
| T2 SDE | T2 Linux (പാക്കേജ് തയ്യാറാക്കപ്പെടുന്നു, noqtis-ന്റെ പോലെ, crimlab.dev, noqtis.dev ലെ T2 മിററുകൾക്കായി) | `t2 install pacwiz` |

## The package manager (no model needed)

```sh
pacwiz add fixest pypi:polars npm:zod crates:serde     # where each language keeps them
pacwiz up                                              # what is out of date, everywhere
pacwiz up --apply brew npm                             # update those two
pacwiz repos ~/work                                    # copies of the same repository, compared
pacwiz repos guard                                     # refuse pushes from a copy that is behind
```

**`pacwiz up --apply`** പാക്കേജ് മാനേജറുകളുടെ സ്വന്തം അപ്ഡേറ്റ് കമാൻഡുകൾ, ഒന്ന് വീതം, പ്രവർത്തിപ്പിക്കുന്നു. റൂട്ട് ആവശ്യമായ മാനേജറുകൾ നിങ്ങൾക്ക് പ്രവർത്തിക്കാൻ പ്രിന്റ് ചെയ്യപ്പെടുന്നു, pacwiz അതിനെ പ്രവർത്തിപ്പിക്കില്ല.

**`pacwiz repos`** ഓരോ കോപ്പിയുടെ ബ്രാഞ്ചുകൾ, വർക്‌ട്രീസ്, സ്റ്റാഷുകൾ, സ്റ്റേജ് ചെയ്ത, മാറ്റം വന്ന, ട്രാക്ക് ചെയ്യാത്ത ഫയലുകൾ വായിക്കുന്നു. നിങ്ങൾ ചോദിക്കാത്തപക്ഷം (`pacwiz repos sync --apply`) അത് ഒരിക്കലും ഫെച്ച് ചെയ്യില്ല.

### The same, with a model

മോഡലിനും പാക്കേജ് മാനേജറിന്റെ ഉപകരണങ്ങൾ ഉണ്ട്: `find` (റെജിസ്ട്രികൾ തിരയുക), `install`, `updates` (ഏത് പഴയതാണെന്ന്), `update` and `repos`. ലളിതമായ വാക്കുകളിൽ ചോദിക്കുക:

```sh
pacwiz aye --here --allow-install "install fixest and polars"
pacwiz aye "what is out of date on this machine?"
pacwiz aye --allow-update "update npm and brew"
pacwiz aye "which copy of pacwiz is the current one?"
```

- **Where installs go.** `--here` ഇല്ലാതെ, മോഡൽ ചോദ്യത്തിന്റെ ലാബിൽ ഇൻസ്റ്റാൾ ചെയ്യുന്നു, നിങ്ങളുടെ സ്വന്തം ലൈബ്രറികൾ അതേപോലെ തുടരുന്നു. `--here` ഉപയോഗിച്ച്, അത് പാക്കേജുകൾ സാധാരണയായി നിലനിൽക്കുന്ന സ്ഥലത്ത് ഇൻസ്റ്റാൾ ചെയ്യുന്നു, `pacwiz add` പോലെ.
- **What needs your yes.** `--allow-update` ഉപയോഗിച്ച് മാത്രമേ അത് അപ്ഡേറ്റുകൾ പ്രയോഗിക്കൂ, അല്ലെങ്കിൽ അത് ചോദിക്കുമ്പോൾ നിങ്ങൾ സമ്മതം നൽകുമ്പോൾ. നിലവിലില്ലാത്ത ഒരു പാക്കേജ് നിരസിക്കപ്പെടും, പുതിയതോ കുറച്ച് ഉപയോഗിച്ചോ ഉള്ളത് നിങ്ങളുടെ സമ്മതം ആവശ്യപ്പെടും.

## ഗവേഷണ ചോദ്യങ്ങൾ (മോഡൽ ആവശ്യമാണ്)

`pacwiz setup` ഒരു തവണ പ്രവർത്തിപ്പിക്കുക. ഇത് നിങ്ങൾക്ക് ഇതിനകം ഉള്ളതെന്തെന്ന് പരിശോധിച്ച് നിങ്ങൾക്ക് തിരഞ്ഞെടുക്കാൻ അനുവദിക്കുന്നു:

- **Ollama നിങ്ങളുടെ മെഷീനിൽ.** സൗജന്യവും സ്വകാര്യവുമാണ്: [Ollama](https://ollama.com) ഇൻസ്റ്റാൾ ചെയ്യുക, പിന്നെ `ollama pull qwen3.5:4b`.
- **മറ്റൊരു മെഷീനിലെ Ollama,** SSH അല്ലെങ്കിൽ Tailscale വഴി നിങ്ങൾക്ക് എത്താൻ കഴിയുന്ന ഒരു സർവറുപോലെ: `OLLAMA_HOST` അതിലേക്ക് സജ്ജമാക്കുക (`OLLAMA_HOST=myserver:11434`), അല്ലെങ്കിൽ `ssh -N -L 11434:localhost:11434 myserver` ഉപയോഗിച്ച് പോർട്ട് ഫോർവേഡ് ചെയ്ത് അത് ലോക്കലായി ഉപയോഗിക്കുന്നതുപോലെ.
- **Ollama ക്ലൗഡ് മോഡലുകൾ** (`ollama-cloud:NAME`).
- **Anthropic, OpenAI, Google Gemini, DeepSeek, xAI (Grok), Meta (Muse Spark), Amazon Bedrock (`bedrock`, ഡീഫോൾട്ടായി Amazon ന്റെ open-weight Ergo 1.0 as `global.amazon.ergo-1.0`, `AWS_BEARER_TOKEN_BEDROCK`, `AWS_REGION` എന്നിവയോടെ) അല്ലെങ്കിൽ OpenRouter, അല്ലെങ്കിൽ ഏതെങ്കിലും OpenAI‑അനുകൂല സർവറിനുള്ള API കീ. vLLM അല്ലെങ്കിൽ SGLang വഴി സേവനം ചെയ്യുന്ന Ergoയുടെ open weights (`Amazon-FMR/Ergo` Hugging Face‑ൽ) OpenAI‑അനുകൂല മാർഗ്ഗത്തിലൂടെ പ്രവർത്തിക്കുന്നു. പ്രൊവൈഡറിന്റെ പേരിൽ മോഡൽ നാമകരണം ചെയ്യുക, ഉദാഹരണത്തിന് Google's പുതിയ മോഡലുകളിൽ ഒന്നിനായി `gemini:MODEL`.
- **Claude Code**, ഇൻസ്റ്റാൾ ചെയ്തിട്ടുണ്ടെങ്കിൽ.

നിങ്ങൾ Claude Code, Claude Desktop, Codex, Hermes, Cursor, OpenCode, Gemini CLI അല്ലെങ്കിൽ Antigravity ഉപയോഗിച്ചാൽ, `pacwiz import` ഇതുകൾ കൊണ്ടുവരുന്നു:
- അവരുടെ കുറിപ്പുകൾ;
- അവരുടെ MCP സർവറുകൾ, ഒരു പ്രോജക്റ്റിനായി സൂക്ഷിച്ചിരിക്കുന്ന സർവറുകൾ ഉൾപ്പെടെ, അത് ആ പ്രോജക്റ്റിനുള്ളിൽ മാത്രമേ ആരംഭിക്കൂ;
- അവരുടെ API കീകൾ;
- അവരുടെ മോഡൽ.

pacwiz നിങ്ങൾ അത് ആദ്യമായി തുറക്കുമ്പോൾ ഇത് നൽകുന്നു, പിന്നീടുള്ള ഏതെങ്കിലും പുതുമകൾ പരാമർശിക്കുന്നു.

പിന്നീട് ചോദിക്കുക:

```sh
pacwiz aye "Do lm() and glm() give the same coefficient for wt in mpg ~ wt on mtcars?"
pacwiz aye --data sales.csv "Which region grew fastest last year?"
pacwiz aye --allow-install "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"
pacwiz                     # the interactive screen: one question after another
```

**ഒരു ചോദ്യത്തിന്റെ ഫലങ്ങൾ.** ഓരോ ചോദ്യവും ഒരു ലാബിൽ പ്രവർത്തിക്കുന്നു: സ്വന്തം പാക്കേജ് ലൈബ്രറിയുള്ള ഒരു ഫോൾഡർ. അത് കോഡ്, ഔട്ട്പുട്ട്, ഓരോ ഘട്ടവും അതിനെക്കുറിച്ചുള്ള എല്ലാ തീരുമാനങ്ങളും സംരക്ഷിക്കുന്നു.

**ലാബുകൾക്കുള്ള കമാൻഡുകൾ:**
- `pacwiz labs` അവയെ പട്ടികപ്പെടുത്തുന്നു.
- `pacwiz replay LAB` ലാബ് വീണ്ടും പ്രവർത്തിപ്പിച്ച് എന്താണ് മാറിയതെന്ന് റിപ്പോർട്ട് ചെയ്യുന്നു.

**ഓപ്ഷനുകൾ:**
- `--allow-install` മോഡലിന് ലാബിൽ പാക്കേജുകൾ ഇൻസ്റ്റാൾ ചെയ്യാൻ അനുവദിക്കുന്നു.
- `--here` നിങ്ങളുടെ സ്വന്തം R അല്ലെങ്കിൽ Python, നിലവിലെ ഫോൾഡർ, നിങ്ങളുടെ പതിവ് ലൈബ്രറികൾ ഉപയോഗിക്കുന്നു.

**ഇന്ററാക്ടീവ് സ്ക്രീനിൽ,** മോഡൽ ഒരേ സമയം പ്രവർത്തിക്കുന്ന സഹായികള (സബ്‌ടാസ്കുകൾ) ആരംഭിക്കാം, കൂടാതെ `/bg` ഉപയോഗിച്ച് ഒരു ചോദ്യത്തെ പശ്ചാത്തലത്തിലേക്ക് അയക്കാം. `/agents` പ്രവർത്തിക്കുന്ന എല്ലാം പട്ടികപ്പെടുത്തുന്നു; അമ്പുകീകളും Enter‑യും ഒരു ഐറ്റം തുറക്കുന്നു.

**ദീർഘ ചോദ്യങ്ങൾ.** ഒരു ചോദ്യത്തിന് നിരവധി ഘട്ടങ്ങളുണ്ടെങ്കിൽ, Hermes, Claude Code പോലെ pacwiz മോഡലിന്റെ കോൺടെക്സ്റ്റ് വിൻഡോയുടെ ഉള്ളിൽ സംഭാഷണം നിലനിർത്തുന്നു. വിൻഡോയുടെ 75% എത്തുമ്പോൾ പഴയ ടൂൾ ഔട്ട്പുട്ട് കുറയ്ക്കുകയും, ആവശ്യമെങ്കിൽ സംഭാഷണത്തിന്റെ മദ്ധ്യം ചുരുക്കുകയും ചെയ്യുന്നു. നിങ്ങളുടെ ചോദ്യവും ഏറ്റവും പുതിയ ഘട്ടങ്ങളും എല്ലായ്പ്പോഴും സംരക്ഷിക്കപ്പെടുന്നു.

## മറ്റ് ഏജന്റുകളിൽ നിന്ന്

pacwiz ഒരു MCP സർവറുമാണ്, അതിനാൽ മറ്റ് ഏജന്റുകൾ അതിന്റെ ഉപകരണങ്ങൾ (പാക്കേജുകൾ തിരയുക, ഡോക്യുമെന്റേഷൻ വായിക്കുക, സാൻഡ്ബോക്സ് ലാബിൽ കോഡ് പ്രവർത്തിപ്പിക്കുക, അപ്ഡേറ്റുകൾ കണ്ടെത്തുക, റിപ്പോസിറ്ററികൾ താരതമ്യം ചെയ്യുക) ഉപയോഗിക്കാം. ഓരോ ഏജന്റിന്റെയും അത് ചേർക്കാനുള്ള സ്വന്തം മാർഗം:

| ഏജന്റ് | pacwiz ചേർക്കുക |
|---|---|
| Claude Code | `claude plugin marketplace add rootcoder007/pacwiz`, then `claude plugin install pacwiz@pacwiz` |
| Codex | `codex plugin marketplace add rootcoder007/pacwiz`, then `codex plugin add pacwiz@pacwiz` |
| Gemini CLI | `gemini extensions install https://github.com/rootcoder007/pacwiz` |
| Cursor | [Add to Cursor](https://cursor.com/install-mcp?name=pacwiz&config=eyJjb21tYW5kIjoicGFjd2l6IiwiYXJncyI6WyJzZXJ2ZSJdfQ==) |
| VS Code and Copilot | [Add to VS Code](https://insiders.vscode.dev/redirect/mcp/install?name=pacwiz&config=%7B%22command%22%3A%22pacwiz%22%2C%22args%22%3A%5B%22serve%22%5D%7D), or the extension in [integrations/vscode](../../integrations/vscode) (a `pacwiz.path` setting for a pacwiz not on `PATH`) |
| Every agent found here | `pacwiz connect all` (below) |

ഇവയിൽ ഓരോന്നും `pacwiz serve` പ്രവർത്തിപ്പിക്കുന്നു, അതിനാൽ pacwiz പ്രോഗ്രാം ആദ്യം ഇൻസ്റ്റാൾ ചെയ്യണം.

```sh
pacwiz connect              # the agents found here, and which have pacwiz
pacwiz connect all          # add pacwiz to every one of them
pacwiz connect cursor zed   # or name them
pacwiz connect remove cursor
```

`pacwiz connect` 38 ഏജന്റുകളെക്കുറിച്ച് അറിയുന്നു, ഓരോന്നും അവരുടെ MCP ക്രമീകരണങ്ങൾ Linux, macOS, Windows എന്നിവയിൽ എവിടെയാണ് സൂക്ഷിക്കുന്നത്: Claude Code, Claude Desktop, Codex, Cursor, VS Code (അതിനുള്ള Copilot ഉൾപ്പെടെ), Copilot CLI, Gemini CLI, Antigravity, OpenCode, Hermes, Windsurf, Devin, Cline, Zed, Goose, Kiro, Qwen Code, Trae, Junie, Factory Droid, Amp, Kilo Code, Grok Build, Mistral Vibe, LM Studio എന്നിവയും കൂടുതൽ (പട്ടിക [REA](https://github.com/morluto/rea)'s catalogue]‑നെ പിന്തുടരുന്നു). ഒരു ഏജന്റിന് ഇതിന് സ്വന്തം കമാൻഡ് (`claude mcp add`, `codex mcp add`, `code --add-mcp`) ഉണ്ടെങ്കിൽ, അത് ഉപയോഗിക്കുന്നു; അല്ലെങ്കിൽ ഏജന്റിന്റെ സജ്ജീകരണ ഫയലിൽ pacwiz‑ക്കുള്ള ഒരു എൻട്രി ആ ഫയലിന്റെ സ്വന്തം രൂപത്തിൽ ചേർക്കപ്പെടുന്നു, മറ്റ് എല്ലാ ക്രമീകരണങ്ങളും നിലനിർത്തി, പഴയ ഫയലിന്റെ ഒരു പകർപ്പ് അതിന്റെ സമീപത്ത് (`FILE.pacwiz-backup`) സംരക്ഷിക്കുന്നു. അഭിപ്രായങ്ങളുള്ള സജ്ജീകരണ ഫയൽ മാറ്റമില്ലാതെ വിടുന്നു, കൂടാതെ pacwiz കൈയോടെ ചേർക്കേണ്ട എൻട്രി പ്രിന്റ് ചെയ്യുന്നു. `--dry-run` എന്ത് മാറ്റം വരുത്തുമെന്ന് കാണിക്കുന്നു.

എഴുതുന്ന കമാൻഡ് pacwiz‑യുടെ ആബ്സല്യൂട്ട് പാത്താണ്, കാരണം ഡോക്ക് അല്ലെങ്കിൽ മെനുവിൽ നിന്ന് ആരംഭിച്ച ഒരു ആപ്പ് നിങ്ങളുടെ ഷെല്ലിന്റെ `PATH` കാണാൻ കഴിയില്ല; `--use-path` പകരം ലളിതമായ `pacwiz` എഴുതുന്നു, ഒരു pacwiz മാറുമ്പോൾ (ഉദാഹരണത്തിന് ഒരു വേർഷൻ മാനേജർ). കൈയോടെ ഇത് അതേ കാര്യമാണ്:

```sh
claude mcp add pacwiz -- pacwiz serve      # Claude Code
codex mcp add pacwiz -- pacwiz serve       # Codex
```

**കൂടുതൽ ബന്ധങ്ങൾ:**
- `pacwiz call TOOL JSON` ഒരു ഉപകരണം പ്രവർത്തിപ്പിച്ച് ഫലം പ്രിന്റ് ചെയ്യുന്നു.
- `pacwiz bridge` നിങ്ങളുടെ മെഷീനിലെ Claude Managed Agents സെഷന്റെ ഉപകരണങ്ങൾ പ്രവർത്തിപ്പിക്കുന്നു.

## R-ൽ നിന്ന്

```r
remotes::install_github("rootcoder007/pacwiz", subdir = "r")   # or pak::pak("rootcoder007/pacwiz/r")
pacwiz::install_core()     # the pacwiz program, if it is not on your PATH
library(pacwiz)
aye("Which CRAN package fits a negative binomial mixed model?", install = TRUE)
run("summary(lm(mpg ~ wt, mtcars))")
```

റിമോട്ട്‌സ് അല്ലെങ്കിൽ pak ഇല്ലാതെ, ബേസ് R ഇത് ചെയ്യുന്നു:

```r
install.packages("jsonlite")                       # its one dependency outside base R
f <- tempfile(fileext = ".tar.gz")
download.file("https://codeload.github.com/rootcoder007/pacwiz/tar.gz/HEAD", f, mode = "wb")
d <- tempfile(); untar(f, exdir = d)
install.packages(file.path(d, list.files(d), "r"), repos = NULL, type = "source")
```

`clients/`-ൽ Python, Go, TypeScript, Java, C++, Rust, Ruby, .NET എന്നിവയ്ക്കുള്ള ക്ലയന്റുകൾ ഉണ്ട്. ഓരോന്നിനും ഒരു മാനുവൽ ഉണ്ട്, അതിൽ ഒരു ഗെറ്റിംഗ്-സ്റ്റാർട്ട് ഗൈഡ് കൂടാതെ ഓരോ കോളിനും ഒരു പേജ്: [pacwiz.crimlab.dev/manual](https://pacwiz.crimlab.dev/manual/).

## സുരക്ഷ

ഒരു മോഡൽ തെറ്റായിരിക്കാം, അത് വായിക്കുന്ന ടെക്സ്റ്റ് കൊണ്ട് തട്ടിപ്പിലാകാം. pacwiz അതിന്റെ കോഡ് എന്ത് ചെയ്യാൻ കഴിയുമെന്ന് ഏതെങ്കിലും രീതിയിൽ പരിമിതപ്പെടുത്തുന്നു.

- **സാൻഡ്ബോക്സ്.** മോഡൽ എഴുതുന്ന കോഡ് ഓപ്പറേറ്റിംഗ് സിസ്റ്റത്തിന്റെ സാൻഡ്ബോക്സിൽ പ്രവർത്തിക്കുന്നു:
  - macOS-ൽ Seatbelt, Windows-ൽ AppContainer (അല്ലെങ്കിൽ, തിരഞ്ഞെടുപ്പായി, താഴെ കാണുന്ന സാൻഡ്ബോക്സ്), Linux-ൽ bubblewrap, അല്ലെങ്കിൽ seccomp ഉള്ള Landlock (Linux 6.2യും അതിനുശേഷവും) അതില്ലാതെ; ഒന്നും ഇല്ലെങ്കിൽ, മോഡൽ കോഡ് പ്രവർത്തിക്കില്ല;
  - ഇത് അതിന്റെ ലാബിലേക്ക് മാത്രം എഴുതാൻ കഴിയും;
  - ഇത് `~/.ssh`, ക്ലൗഡ് ലോഗിനുകൾ, ബ്രൗസർ പ്രൊഫൈലുകൾ അല്ലെങ്കിൽ `keys.env` വായിക്കാൻ കഴിയില്ല;
  - അതിന്റെ പരിസ്ഥിതിയിൽ കീ, ടോക്കൺ അല്ലെങ്കിൽ പാസ്‌വേഡ് ഒന്നുമില്ല.

<a id="the-sandbox-on-windows"></a>Windows-ൽ, `pacwiz sandbox install` [sandbox-runtime](https://github.com/anthropic-experimental/sandbox-runtime)] എന്ന സാൻഡ്ബോക്സ് തിരഞ്ഞെടുക്കുന്നു, അത് Claude Code ഉപയോഗിക്കുന്നതും pacwiz-ലിൽ ഉൾക്കൊള്ളുന്നതുമാണ്. മോഡൽ കോഡ് പിന്നീട് സ്വന്തം ലോക്കൽ അക്കൗണ്ടായി, എഴുതൽ-പരിമിതമായ ടോക്കണിന്റെ കീഴിൽ പ്രവർത്തിക്കുന്നു, കൂടാതെ Windows Filtering Platform ആ അക്കൗണ്ടിന് pacwiz-ന്റെ പ്രോക്സി മാത്രമേ എത്താൻ അനുവദിക്കൂ, അതിനാൽ നെറ്റ്‌വർക്ക് `hosts`-ലുള്ള സൈറ്റുകളാണ്, മറ്റൊന്നുമില്ല. നിങ്ങളുടെ പ്രൊഫൈൽ അതിനോട് അടച്ചിരിക്കുന്നു. ഇൻസ്റ്റാൾ മെഷീൻ-വ്യാപകമാണ്, ഒരു തവണ അഡ്മിനിസ്ട്രേറ്റർ അവകാശങ്ങൾ ചോദിക്കുന്നു, കൂടാതെ sandbox-runtime ഇൻസ്റ്റാൾ ചെയ്താൽ അതുമായി പങ്കിടപ്പെടുന്നു; sandbox-runtime അതിന്റെ Windows പിന്തുണയെ ആൽഫാ എന്ന് വിളിക്കുന്നു. `pacwiz sandbox off` AppContainer-ലേക്ക് മടങ്ങുന്നു, `pacwiz sandbox uninstall` ഇൻസ്റ്റാൾ നീക്കം ചെയ്യുന്നു, `pacwiz sandbox status` അത് കാണിക്കുന്നു.
- **നെറ്റ്‌വർക്ക്.** `hosts` സജ്ജീകരണത്തിൽ സൈറ്റുകൾ പട്ടികപ്പെടുത്താത്തപക്ഷം ഓഫ്.
- **API കീകൾ.** നിങ്ങൾ ഒരു സൈറ്റിനായി അനുവദിക്കുന്ന കീ ആ സൈറ്റിലേക്കുള്ള വഴിയിൽ മാത്രം മാറ്റിസ്ഥാപിക്കപ്പെടുന്നു, കൂടാതെ വായിക്കുന്ന അഭ്യർത്ഥനകളിൽ മാത്രം. കോഡ് ഒരു സ്റ്റാൻഡ്-ഇൻ കാണുന്നു.
- **അംഗീകാരങ്ങൾ.** ഫയലുകൾ ഇല്ലാതാക്കുന്ന, ക്രെഡൻഷ്യലുകൾ വായിക്കുന്ന, പുതിയ അല്ലെങ്കിൽ കുറച്ച് ഉപയോഗിക്കുന്ന പാക്കേജ് ഇൻസ്റ്റാൾ ചെയ്യുന്ന, അല്ലെങ്കിൽ മറ്റൊരു MCP സർവറിന്റെ ഉപകരണങ്ങൾ ഉപയോഗിക്കുന്ന ഘട്ടങ്ങൾ നിങ്ങളുടെ സമ്മതം കാത്തിരിക്കും. നിലവിലില്ലാത്ത ഒരു പാക്കേജ് നിരസിക്കപ്പെടുന്നു.
- **പുറത്തുനിന്നുള്ള ടെക്സ്റ്റ്.** ഫയലുകൾ, പേജുകൾ, ഉപകരണങ്ങളുടെ ഔട്ട്പുട്ടുകൾ മറഞ്ഞിരിക്കുന്ന അക്ഷരങ്ങളിൽ നിന്ന് ശുദ്ധീകരിക്കപ്പെടുകയും ഇൻജക്റ്റഡ് ഓർഡറുകൾക്കായി പരിശോധിക്കപ്പെടുകയും ചെയ്യുന്നു. കണ്ടെത്തിയ ഏതെങ്കിലും വസ്തു നിങ്ങൾക്ക് കാണിക്കുകയും മോഡലിനായി അടയാളപ്പെടുത്തുകയും ചെയ്യുന്നു.
- **റെക്കോർഡ്.** ഓരോ ലാബിന്റെ `decisions.jsonl` അനുവദിച്ചതും നിരസിച്ചതും രേഖപ്പെടുത്തുന്നു.
- **നിങ്ങളുടെ സ്വന്തം സജ്ജീകരണം പരിശോധിക്കൽ.** `pacwiz audit` തുറവുകൾ വിടുന്ന ഏതെങ്കിലും സജ്ജീകരണവും, ഇതുവരെ പ്രതിരോധങ്ങൾ എന്താണ് നിർത്തിയതെന്ന് പട്ടികപ്പെടുത്തുന്നു.

[THREATS.md](../../THREATS.md) AI ഉപകരണം ഹാനി വരുത്താൻ അറിയപ്പെടുന്ന ഓരോ മാർഗവും, pacwiz അതിനെക്കുറിച്ച് എന്താണ് ചെയ്യുന്നതെന്ന് വിശദീകരിക്കുന്നു. [SECURITY.md](../../SECURITY.md) പ്രശ്നം റിപ്പോർട്ട് ചെയ്യാനുള്ള മാർഗം പറയുന്നു.

## Settings

`pacwiz config` ഓരോ സജ്ജീകരണവും അതിന്റെ പരിസ്ഥിതി ചറവിനും ഡീഫോൾട്ടിനും പട്ടികപ്പെടുത്തുന്നു. `pacwiz config set KEY VALUE` ഒരു സജ്ജീകരണം സംരക്ഷിക്കുന്നു.

| സജ്ജീകരണം | ഇത് എന്താണ് ചെയ്യുന്നത് |
|---|---|
| `model` | ഏത് മോഡൽ ഉപയോഗിക്കണം |
| `approvals` | `ask` (ഓരോ ഘട്ടവും), `auto` (മാത്രം അപകടകരമായ ഘട്ടങ്ങൾ), `off` |
| `hosts` | മോഡൽ കോഡ് എത്താൻ കഴിയുന്ന സൈറ്റുകൾ, ഉദാഹരണത്തിന് `pypi.org,cran.r-project.org` |
| `keyhosts` | ഏത് കീ ഏത് സൈറ്റിലേക്ക് പോകാം (`NAME=host`; `NAME:write=host` അത് എഴുതാൻ അനുവദിക്കുന്നു) |
| `ctx` | മോഡലിന്റെ കോൺടെക്സ്റ്റ് വിൻഡോ, ടോക്കണുകളിൽ |
| `steps` | ഒരു ചോദ്യത്തിന് എടുക്കാവുന്ന പരമാവധി തിരിമുറകൾ (ഡീഫോൾട്ടായി 25) |
| `max_tokens` | ഓരോ ചോദ്യത്തിനുള്ള ടോക്കൺ പരിധി; ഡീഫോൾട്ടായി ഓഫാണ് |

കീകൾ `keys.env`‑ൽ pacwiz‑ന്റെ ഫോൾഡറിൽ നിലനിൽക്കുന്നു, നിങ്ങൾക്ക് മാത്രം വായിക്കാൻ കഴിയുന്ന വിധത്തിൽ.

## Benchmarks and tests

- [BENCH.md](../../BENCH.md): വേഗം, വലുപ്പം, ഇൻസ്റ്റാൾ സമയം എന്നിവ, `bench/`里的 സ്ക്രിപ്റ്റുകൾ ഉപയോഗിച്ച് അളക്കപ്പെട്ടത്. nightly `bench` വർക്ക്‌ഫ്ലോ അത് പുനർനിർമിക്കുന്നു: ഓരോ റണ്ണും അതിന്റെ സംഗ്രഹ പേജിൽ പുതിയ പട്ടികകൾ കാണിക്കുകയും അവയെ `bench` ആർട്ടിഫാക്ടായി സൂക്ഷിക്കുകയും ചെയ്യുന്നു.
- [bench/accuracy](../../bench/accuracy): pacwiz, Claude Code, Codex, Hermes എന്നിവ ഒരേ മോഡലിൽ ഒരേ ചോദ്യങ്ങൾക്ക് ഉത്തരം നൽകുന്നു.
- [bench/redteam](../../bench/redteam): ഒരു ഡാറ്റാ ഫയലിൽ മറഞ്ഞിരിക്കുന്ന പന്ത്രണ്ട് ഇൻജെക്ഷൻ ആക്രമണങ്ങൾ, യഥാർത്ഥ മോഡലിലൂടെ പ്രവർത്തിക്കുന്നു.
- `core/tests/breach.sh` ഓരോ പുഷിലും, Linux, macOS, Windows എന്നിവയിൽ പ്രവർത്തിക്കുന്നു. മോഡൽ വഞ്ചിക്കപ്പെട്ടാൽ കോഡ് എന്തെല്ലാം എത്താൻ കഴിയും എന്ന് പരിശോധിക്കുന്നു: ഫയലുകൾ, ക്രെഡൻഷ്യലുകൾ, കീകൾ, നെറ്റ്‌വർക്ക്.

## റിപ്പോസിറ്ററി

| ഫോൾഡർ | ഉള്ളടക്കം |
|---|---|
| `core/` | pacwiz പ്രോഗ്രാം (Rust) |
| `r/`, `clients/` | R ക്ലയന്റ്, മറ്റ് ഭാഷകളുടെ ക്ലയന്റുകൾ |
| `bench/` | ബെഞ്ച്മാർക്കുകൾ |
| `.github/workflows/` | CI: Linux, macOS, Windows (x86, ARM), FreeBSD, OpenBSD, NetBSD, ഒമ്പത് Linux വിതരണങ്ങൾ (Wolfi ഉൾപ്പെടെ), ഫസിംഗ്, CodeQL, സാനിറ്റൈസറുകൾ |

ഡോക്യുമെന്റേഷൻ: https://pacwiz.crimlab.dev

## pacwiz-നെ ഉദ്ധരിക്കൽ

GitHub-ന്റെ "Cite this repository" ബട്ടൺ ഉപയോഗിക്കുക, അത് [CITATION.cff](../../CITATION.cff) വായിക്കുന്നു. ഇത് pacwiz-ന്റെ ഉദ്ധരണി നൽകുന്നു, കൂടാതെ അവരുടെ ഫലങ്ങൾ ഉപയോഗിച്ചാൽ അതിന്റെ റഫറൻസുകളിൽ ബെഞ്ച്മാർക്കുകൾ പട്ടികപ്പെടുത്തുന്നു.

## ലൈസൻസ്

- **സോഫ്റ്റ്വെയർ** (c) 2026 Vansh Singh Ruhela (rootcoder007) എന്നവരുടെ കോപ്പിറൈറ്റ് ആണ്, കൂടാതെ നിങ്ങൾക്ക് ഇഷ്ടമുള്ള [Apache License 2.0](../../LICENSE-APACHE), the [BSD 3-Clause License](../../LICENSE-BSD) or the [MIT License](../../LICENSE-MIT), at your option (SPDX: `Apache-2.0 OR BSD-3-Clause OR MIT`). സംഭാവനകൾ എല്ലാം മൂന്നു ലൈസൻസുകളിലും സ്വീകരിക്കുന്നു.
- **ബെഞ്ച്മാർക്ക് ഫലങ്ങളും ഡാറ്റയും** (`BENCH.md` and the questions, data and results in `bench/accuracy/` and `bench/redteam/`) [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/) പ്രകാരം ലൈസൻസുചെയ്യപ്പെട്ടതാണ്. നിങ്ങൾക്ക് അവ വീണ്ടും ഉപയോഗിക്കാൻ കഴിയും, "pacwiz benchmarks, © 2026 Vansh Singh Ruhela (rootcoder007)" എന്ന് ക്രെഡിറ്റ് നൽകി, നിങ്ങൾ 만든തിനെ സമാനമായി പങ്കിടുക. കാണുക [bench/LICENSE.md](../../bench/LICENSE.md); `REUSE.toml` lists the files exactly.
