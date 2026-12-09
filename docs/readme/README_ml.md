<!-- languages -->
<div align="center">

<sub>[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · **മലയാളം** · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md) · [Български](README_bg.md)</sub>

</div>
<!-- /languages -->

> മലയാളം: translated from [README.md](../../README.md) by a model (gpt-oss:120b-cloud) and checked by [translate.py](translate.py); README.md is the reference. <!-- source 12f4cde8143b8c44 -->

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

pacwiz ഏഴ് ഭാഷകളുടെ പാക്കേജുകൾ ഇൻസ്റ്റാൾ ചെയ്യുകയും അപ്ഡേറ്റ് ചെയ്യുകയും ചെയ്യുന്നു, നിങ്ങളുടെ git റിപ്പോസിറ്ററികളുടെ പകർപ്പുകൾ ട്രാക്ക് ചെയ്യുന്നു, കൂടാതെ നിങ്ങൾ ഒരു മോഡൽ നൽകുകയാണെങ്കിൽ, സാൻഡ്ബോക്സിൽ കോഡ് പ്രവർത്തിപ്പിച്ച് ഗവേഷണ ചോദ്യങ്ങൾക്ക് ഉത്തരം നൽകുന്നു.

പാക്കേജ് മാനേജർ സ്വതന്ത്രമായി പ്രവർത്തിക്കുന്നു, AI ഇല്ലാതെ. ഒരു മോഡൽ ഉപയോഗിച്ച്, നിങ്ങൾക്ക് സാധാരണ വാക്കുകളിൽ ഇതിനെക്കുറിച്ച് ചോദിക്കാം: ഈ പാക്കേജുകൾ ഇൻസ്റ്റാൾ ചെയ്യുക, എന്താണ് പഴയതെന്ന്, ഈ മാനേജർമാരെ അപ്ഡേറ്റ് ചെയ്യുക.

## റിപ്പോസിറ്ററി വ്യാപനം, കൂടാതെ pacwiz അതിനെക്കുറിച്ച് എന്താണ് ചെയ്യുന്നത്

കോഡിംഗ് ഏജന്റുകൾ സ്വതന്ത്രമായി ക്ലോൺ ചെയ്യുകയും, പകർപ്പുകൾ ഉണ്ടാക്കുകയും, വർക്ക്‌ട്രികളേയും ചേർക്കുകയും ചെയ്യുന്നു, അതേ പ്രോജക്റ്റ് പല ഫോൾഡറുകളിലും പല മെഷീനുകളിലും എത്തുന്നു. pacwiz വികസിപ്പിച്ചിരിക്കുന്ന മെഷീനിൽ, `pacwiz repos` കണ്ടെത്തി, 2026-12-09-ന്:

| | |
|---|---|
| പ്രോജക്റ്റുകൾ | 49 |
| അവയുടെ പകർപ്പുകൾ (ക്ലോണുകൾ, പകർന്ന ഫോൾഡറുകൾ, വർക്ക്‌ട്രികൾ) | 258 |
| വർക്ക്‌ട്രികൾ | 151 |
| ഒരു പ്രോജക്റ്റിന്റെ ഏറ്റവും കൂടുതൽ പകർപ്പുകൾ | 60 |
| പുഷ് ചെയ്യാത്ത കമ്മിറ്റുകൾ ഉള്ള പകർപ്പുകൾ | 104 |
| റിമോട്ട്‌ക്കു പിന്നിൽ ഉള്ള പകർപ്പുകൾ | 128 |
| ആവശ്യമായ ഒന്നുമില്ലാത്ത സ്പെയർ പകർപ്പുകൾ | 83 |

പിന്നിൽ ഉള്ള ഒരു പകർപ്പിൽ ചെയ്ത പ്രവർത്തനം, പുഷ് ചെയ്യുമ്പോൾ GitHub-ലുള്ള പ്രവർത്തനം തിരിച്ചു മാറ്റാൻ കഴിയും; സ്പെയർ പകർപ്പിൽ വിട്ടുപോകുന്ന പ്രവർത്തനം എളുപ്പത്തിൽ നഷ്ടമാകും. pacwiz ഇത് കൈവശം വെയ്ക്കുന്നു:

- `pacwiz repos` ഓരോ പകർപ്പും അതിന്റെ ആദ്യ കമ്മിറ്റിനെ അടിസ്ഥാനമാക്കി ഗ്രൂപ്പ് ചെയ്യുന്നു, പ്രധാന പകർപ്പ് നാമകരണം ചെയ്യുന്നു, കൂടാതെ ഓരോന്നും നിലവിലുള്ളതോ, പിന്നിലോ, പുഷ് ചെയ്യാത്ത കമ്മിറ്റുകൾ അല്ലെങ്കിൽ മാറ്റം വന്ന ഫയലുകൾ ഉള്ളതോ, അല്ലെങ്കിൽ സ്പെയർ ആണോ എന്ന് പറയുന്നു.
- `pacwiz repos check --push` പുഷ് ചെയ്യാൻ അപകടകരമായ ഒരു പകർപ്പിൽ 1 എന്ന എക്സിറ്റ് കോഡ് നൽകുന്നു, കൂടാതെ `pacwiz repos guard` ആ പരിശോധനയെ പ്രീ‑പുഷ് ഹുക്കായി ഇൻസ്റ്റാൾ ചെയ്യുന്നു; `pacwiz repos check hook` Claude Code ഹുക്കിനും അതേ രീതിയാണ്, അതിനാൽ ഏജന്റ് പഴയ പകർപ്പിൽ നിന്ന് പുഷ് ചെയ്യുന്നതിന് മുമ്പ് നിർത്തപ്പെടുന്നു.
- `pacwiz repos sync --apply` പ്രധാന പകർപ്പുകൾ ഫാസ്റ്റ്‑ഫോർവേഡ് ചെയ്യുന്നു; `pacwiz repos tidy --apply` സ്പെയർ പകർപ്പുകൾ ഒരു അറ്റിക്കിലേക്ക് മാറ്റി, ഒരിക്കലും ഡിലീറ്റ് ചെയ്യില്ല.
- `pacwiz repos --on machine1,machine2` മെഷീനുകൾക്കിടയിൽ, ssh വഴി, അതേ പ്രവർത്തനം ചെയ്യുന്നു.
- മോഡലിന് ഇത് `repos` ഉപകരണമായി ഉണ്ട്, യഥാർത്ഥ റിപ്പോസിറ്ററി ഏത് ഫോൾഡറാണെന്ന് ഉറപ്പില്ലാത്തപ്പോൾ കമ്മിറ്റ് ചെയ്യുന്നതോ പുഷ് ചെയ്യുന്നതോ മുമ്പ് ഇത് വിളിക്കുന്നു.

## ഉപയോഗങ്ങൾ

- **ഒരു പ്രോജക്റ്റ് ഒരേ സമയം പല ഭാഷകളിലും സജ്ജമാക്കുക.** `pacwiz add fixest pypi:polars npm:typescript` ഓരോ പാക്കേജും അതിന്റെ സ്വന്തം ഭാഷ പ്രതീക്ഷിക്കുന്ന സ്ഥലത്ത്, അതിന്റെ ആശ്രിതങ്ങളോടുകൂടി ഇൻസ്റ്റാൾ ചെയ്യുന്നു. ഇതിനകം ഉള്ള, പക്ഷേ ഏറ്റവും പുതിയ റിലീസിനേക്കാൾ പഴയ പതിപ്പുള്ള ഒരു പാക്കേജ് (CRAN, r-universe, GitHub, PyPI, npm, crates.io, Go, RubyGems) അതിന്റെ ഏറ്റവും പുതിയ പതിപ്പിലേക്ക് അപ്ഡേറ്റ് ചെയ്യപ്പെടുന്നു, കൂടാതെ pacwiz അത് പറയുന്നു, എന്തെങ്കിലും ഇൻസ്റ്റാൾ ചെയ്തതിനാൽ പഴയ കോപ്പി നിലനിർത്തുന്നതിന് പകരം. അവരുടെ ആശ്രിതങ്ങളിലേയ്ക്ക് പുതിയ റിലീസ് (R, Python) ഉള്ളവയും പട്ടികപ്പെടുത്തുകയും ഓഫർ ചെയ്യുകയും ചെയ്യുന്നു; `pacwiz add --deps` ചോദിക്കാതെ അവയെ അപ്ഡേറ്റ് ചെയ്യുന്നു.

- **ഒരു മുഴുവൻ മെഷീൻ അപ്‌ഡേറ്റുചെയ്യുക.** `pacwiz up` 24 പാക്കേജ് മാനേജറുകളെ (Homebrew, apt, apk, npm, uv, cargo, R, winget, Scoop എന്നിവ) എന്താണ് പഴയതെന്ന് ചോദിക്കുന്നു, കൂടാതെ ഏതെങ്കിലും മാനേജർ ട്രാക്ക് ചെയ്യാത്ത git ക്ലോണുകളും GitHub ഇൻസ്റ്റാളുകളും പരിശോധിക്കുന്നു. `pacwiz up --apply` അവയെ അപ്ഡേറ്റ് ചെയ്യുന്നു.

- **റിപ്പോസിറ്ററിയുടെ തെറ്റായ കോപ്പിയിൽ പ്രവർത്തിക്കുന്നത് നിർത്തുക.** ഒരേ പ്രോജക്റ്റ് പല സ്ഥലങ്ങളിലും ക്ലോൺ ചെയ്തിട്ടുണ്ടെങ്കിൽ, `pacwiz repos` ഏത് കോപ്പി നിലവിലുള്ളതാണെന്ന്, ഏത് പിന്നിലാണെന്ന്, അല്ലെങ്കിൽ പുഷ് ചെയ്യാത്ത പ്രവർത്തനം ഉള്ളതാണെന്ന് പറയുന്നു. `pacwiz repos guard` പഴയ കോപ്പിയിൽ നിന്ന് പുഷ് ചെയ്യുന്നത് തടയുന്ന ഒരു പരിശോധന ചേർക്കുന്നു. `pacwiz repos --on machine1,machine2` ssh വഴി പല മെഷീനുകളിലുമുള്ള കോപ്പികളെ താരതമ്യം ചെയ്ത് ഏത് മെഷീനിൽ ഏറ്റവും പുതിയത് ഉള്ളതെന്ന് പറയുന്നു.

- **യഥാർത്ഥ കോഡോടെ ഒരു സ്ഥിതിവിവരശാസ്ത്ര അവകാശവാദം പരിശോധിക്കുക.** `pacwiz aye "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"` ഒരു മോഡൽ രണ്ടും പ്രവർത്തിപ്പിച്ച്, സംഖ്യകളും അവ സൃഷ്ടിച്ച കോഡും സഹിതം ഉത്തരം നൽകുന്നു. ഓരോ ഘട്ടവും സംരക്ഷിക്കപ്പെടുന്നു, കൂടാതെ `pacwiz replay` പാക്കേജ് അപ്ഡേറ്റ് കഴിഞ്ഞ് അത് വീണ്ടും പ്രവർത്തിപ്പിച്ച് എന്താണ് മാറിയതെന്ന് കാണിക്കുന്നു.

- **ഉത്തരം മാത്രം അല്ല, അവലോകകനു പരിസ്ഥിതിയും കൈമാറുക.** `pacwiz export LAB` ഒരു ചോദ്യത്തിന്റെ ഓരോ ഘട്ടവും ഏത് പതിപ്പിൽ (`renv.lock`, `requirements.txt`, `package.json`) ലോഡ് ചെയ്തുവെന്ന്, ഘട്ടങ്ങളേയും, `run.sh` എന്നിവയും Dockerfile-ഉം എഴുതുന്നു, അതിനാൽ ഫലം pacwiz ഇല്ലാതെ വീണ്ടും നിർമ്മിക്കുകയും പ്രവർത്തിപ്പിക്കുകയും ചെയ്യാം.

- **മോഡലിന് നിങ്ങളുടെ മെഷീൻ കൈമാറാതെ ഒരു ഡാറ്റ ഫയൽ വിശകലനം ചെയ്യുക.** `pacwiz aye --data survey.csv "..."` മോഡലിന്റെ കോഡ് സാൻഡ്ബോക്സിൽ പ്രവർത്തിപ്പിക്കുന്നു: അത് അതിന്റെ ലാബിൽ മാത്രം എഴുതുന്നു, നിങ്ങളുടെ ക്രെഡൻഷ്യലുകൾ വായിക്കാൻ കഴിയില്ല, നിങ്ങൾ അനുവദിക്കാത്ത ഏതെങ്കിലും വെബ്സൈറ്റിലേക്കും എത്തില്ല.

- **പ്രസിദ്ധീകരിക്കുന്നതിന് മുമ്പ് ഒരു പേരിന്റെ ലഭ്യത പരിശോധിക്കുക.** `pacwiz name mylib` ഒരേ സമയം 33 രജിസ്ട്രികളും വിതരണങ്ങളും (crates.io, PyPI, npm, CRAN, Bioconductor, Maven Central, conda-forge, Homebrew, Debian, Fedora, Arch, AUR, Nixpkgs, Docker Hub, GitHub എന്നിവ) ചോദിച്ച്, പേരിന്റെ ലഭ്യതയും ഉപയോഗിച്ചിരിക്കുന്നതും എവിടെയെന്ന് പറയുന്നു. ഉത്തരം നൽകാത്ത രജിസ്ട്രി അതുപോലെ റിപ്പോർട്ട് ചെയ്യപ്പെടും, സ്വതന്ത്രം എന്ന് ഒരിക്കലും പറയില്ല.

- **ഏതെങ്കിലും ഡാറ്റാബേസ് വായിക്കുക.** `pacwiz db TARGET` SQLite, PostgreSQL, MySQL, MariaDB, SQL Server, Oracle, ClickHouse, MongoDB, Redis, DuckDB, Parquet/CSV/JSON ഫയലുകൾ, ArcticDB എന്നിവയുടെ പട്ടിക, വിവരണം, ക്വെറികൾ എന്നിവ ഓരോന്നും സ്വന്തം ഡ്രൈവർ വഴി, വായിക്കാൻ മാത്രം, സാൻഡ്ബോക്സിൽ നടത്തുന്നു; മോഡലിന് db ഉപകരണത്തോടു സമാനമായ ഫലങ്ങൾ ലഭിക്കുന്നു. DuckDB, അവരുടെ ഡ്രൈവർ ഇൻസ്റ്റാൾ ചെയ്യാൻ കഴിയാത്ത സാഹചര്യങ്ങളിൽ PostgreSQL, MySQL എന്നിവയുടെ സ്ഥാനത്ത് പ്രവർത്തിക്കുന്നു.

- **നിങ്ങളുടെ എഡിറ്ററിൽ നിന്ന് ഉപയോഗിക്കുക.** `pacwiz editor install nvim` Neovim-ലേക്ക് :Pacwiz (തിരഞ്ഞെടുപ്പോടെ ചോദിക്കുക), :PacwizRun (സാൻഡ്ബോക്സ്ഡ് ലാബിലെ ബഫർ) എന്നിവയും റിപ്പോർട്ടുകളും ചേർക്കുന്നു; `pacwiz editor install obsidian VAULT` Obsidian നോട്ടിന് pacwiz ചോദിക്കുകയും അതിന്റെ കോഡ് ബ്ലോക്കുകൾ പ്രവർത്തിപ്പിക്കുകയും ചെയ്യാൻ അനുവദിക്കുന്നു, ഉത്തരങ്ങൾ നോട്ടിൽ സംരക്ഷിക്കപ്പെടുന്നു.

- **നിങ്ങൾ ഷിപ്പ് ചെയ്യുന്നതിന് മുമ്പ് അറിയപ്പെടുന്ന ദുര്ബലതകൾ പരിഹരിക്കുക.** `pacwiz vulns` എല്ലാ ആശ്രിതങ്ങളും (Rust, npm, R, Python, Ruby, .NET, Go) OSV.dev-നോട് താരതമ്യം ചെയ്യുന്നു: ലോക്ക്ഫയലുകൾ (Cargo.lock, package-lock.json, requirements ഫയലുകൾ, Gemfile.lock, packages.lock.json, go.sum, renv.lock) ഫോൾഡറിലും അതിന്റെ ഉപഫോൾഡറുകളിലും സൂചിപ്പിക്കുന്നവ, ഈ മെഷീനിൽ ഇൻസ്റ്റാൾ ചെയ്തിരിക്കുന്നവയല്ല. OSV.dev GitHub-ന്റെ ഉപദേശങ്ങൾ, NVD-യുടെ CVE-കൾ, ഓരോ ഇക്കോസിസ്റ്റത്തിന്റെ സ്വന്തം ഡാറ്റാബേസ് എന്നിവ ശേഖരിക്കുന്നു; ഓരോ കണ്ടെത്തലും അതിന്റെ CVE, ഗുരുത്വം, CWE, ആക്രമിക്കാരന് കോഡ് പ്രവർത്തിപ്പിക്കാൻ (RCE) അനുവദിക്കുന്നുണ്ടോ, അതിനെ പരിഹരിക്കുന്ന പതിപ്പ് എന്നിവയോടുകൂടി വരുന്നു. `pacwiz vulns --fix` ആ പതിപ്പുകൾ പ്രോജക്റ്റിന്റെ സ്വന്തം ഉപകരണങ്ങളിലൂടെ (പ്രോജക്റ്റിന്റെ പരിസ്ഥിതിയിൽ, നിങ്ങളുടെ സിസ്റ്റത്തിൽ അല്ല) ഇൻസ്റ്റാൾ ചെയ്യുകയും, ഒന്നും ശേഷിക്കാത്തവരെ വരെ വീണ്ടും പരിശോധിക്കുകയും ചെയ്യുന്നു. ഒന്നെങ്കിലും ശേഷിച്ചിരിക്കുമ്പോൾ അത് നോൺ-സീറോ എക്സിറ്റ് നൽകുന്നു, അതിനാൽ CI അതിനെ ഗേറ്റ് ചെയ്യാം; മോഡലിന് ഇത് vulns ഉപകരണമായി ലഭ്യമാണ്. “Known” എന്നത് പ്രസിദ്ധീകരിച്ചതാണ് അർത്ഥം: ആരും റിപ്പോർട്ട് ചെയ്യാത്ത ഒരു ദോഷം ഏതെങ്കിലും ഡാറ്റാബേസിലും ഇല്ല.

- **rOpenSci, CRAN അവലോകകർ ചെയ്യുന്ന രീതിയിൽ R പാക്കേജ് അവലോകനം ചെയ്യുക.** `pacwiz review` goodpractice (R CMD check, ലൈനു ലൈനായി ടെസ്റ്റ് കവറേജ്, സങ്കീർണ്ണത, lintr-ന്റെ ലിന്ററുകൾ, സ്പെല്ലിംഗ്, അതിന്റെ ഉപദേശം) പ്രവർത്തിപ്പിക്കുകയും, rOpenSci-യുടെ സ്ഥിതിവിവരശാസ്ത്ര സോഫ്റ്റ്വെയർ സ്റ്റാൻഡേർഡുകൾ (`@srrstats` ടാഗുകൾ) കീഴിലുള്ള ഒരു പാക്കേജിനായി srr എല്ലാ സ്റ്റാൻഡേർഡുകളും പാലിച്ചിട്ടുണ്ടോ എന്ന് പരിശോധിക്കുകയും ചെയ്യുന്നു. ഉപകരണങ്ങളും പാക്കേജിന്റെ ആശ്രിതങ്ങളും pacwiz-ന്റെ സ്വന്തം ലൈബ്രറിയിലേക്ക്, നിലവിലെ പതിപ്പുകളിൽ, നിങ്ങളുടെതിലേക്ക് ഒരിക്കലും പോകാതെ. ഒന്നെങ്കിലും പരിഹരിക്കേണ്ടതുണ്ടെങ്കിൽ അത് നോൺ-സീറോ എക്സിറ്റ് നൽകുന്നു, അതിനാൽ CI അതിനെ ഗേറ്റ് ചെയ്യാം. പാക്കേജിന്റെ സ്വന്തം ടെസ്റ്റുകളും ഉദാഹരണങ്ങളും നിങ്ങൾ പോലെ പ്രവർത്തിക്കുന്നു: ഇത് നിങ്ങളുടെ സ്വന്തം പാക്കേജുകൾക്കാണ്, അതിനാൽ മോഡൽ അത് വിളിക്കാൻ കഴിയുന്ന ഉപകരണമല്ല.

- **നിങ്ങൾ ആശ്രയിക്കുന്ന ലൈസൻസുകൾ പരിശോധിക്കുക.** `pacwiz license` ഓരോ ആശ്രിതവും (Rust, npm, R, Python) ഏത് ലൈസൻസിന്റെ കീഴിലാണ് എന്ന് വായിച്ച്, നിങ്ങളുടെ ലൈസൻസിനോട് പൊരുത്തപ്പെടുന്നവ, മുഴുവൻ പ്രോഗ്രാമിനെ GPL കീഴിലാക്കുന്നവ, സംഘർഷം സൃഷ്ടിക്കുന്നവ, നിങ്ങൾക്ക് സ്വീകരിക്കാവുന്ന ലൈസൻസുകൾ എന്നിവ പറയുന്നു; `pacwiz license Apache-2.0 in GPL-2.0-only` ഒരു ചോദ്യത്തിന് ഉത്തരം നൽകുന്നു. സംഘർഷം ഉണ്ടായാൽ അത് നോൺ-സീറോ എക്സിറ്റ് നൽകുന്നു, അതിനാൽ CI അതിനെ ഗേറ്റ് ചെയ്യാം. ഇത് ലൈസൻസ് പേരുകൾ വായിക്കുന്നു, ടെക്സ്റ്റുകൾ അല്ല: ഇത് ചോദ്യങ്ങൾ കണ്ടെത്തുന്നു, നിയമോപദേശം അല്ല.

- **മറ്റു ഏജന്റുകൾക്ക് സുരക്ഷിതമായി അതേ ഉപകരണങ്ങൾ നൽകുക.** `pacwiz serve` pacwiz-ന്റെ ഉപകരണങ്ങൾ Claude Code, Codex, Cursor, ഏതെങ്കിലും MCP ക്ലയന്റുകൾക്ക്, അതേ സാൻഡ്ബോക്സും പുറം ടെക്സ്റ്റിനുള്ള അതേ പരിശോധനകളും നൽകി ഓഫർ ചെയ്യുന്നു. മറുവശത്ത്, `pacwiz mcp add rea` pacwiz-ന്റെ മോഡലിന് [REA](https://github.com/morluto/rea)'s reverse-engineering tools, and `pacwiz mcp add sculta` [Sculta](https://github.com/wrong-nebula/sculta)'s 3D modelling] നൽകുന്നു; ഏതെങ്കിലും MCP സർവർ അതേ രീതിയിൽ ചേർക്കാം.

## Requirements

| | |
|---|---|
| **സിസ്റ്റങ്ങൾ** | Linux (x86_64, aarch64; glibc അല്ലെങ്കിൽ musl), macOS (Apple silicon, Intel), Windows (x86_64, arm64): തയ്യാറായി നിർമ്മിച്ചവ. FreeBSD, OpenBSD, NetBSD: ഇൻസ്റ്റാളർ വഴി സോഴ്‌സിൽ നിന്ന് നിർമ്മിച്ചവ (CI നിർമ്മാണങ്ങളും മൂന്നു പ്ലാറ്റ്ഫോംമുകളും ടെസ്റ്റ് ചെയ്യുന്നു). |
| **സാൻഡ്ബോക്സ്** | macOS (Seatbelt), Windows (AppContainer) അല്ലെങ്കിൽ Linux 5.13യും അതിനുശേഷവും (Landlock, seccomp) എന്നിവയിൽ ഇൻസ്റ്റാൾ ചെയ്യേണ്ടതില്ല. Linux-ൽ, നിങ്ങളുടെ `hosts` സജ്ജീകരണത്തിലെ സൈറ്റുകൾക്ക് മോഡൽ കോഡ് എത്തേണ്ടതുണ്ടെങ്കിൽ, അല്ലെങ്കിൽ നിങ്ങളുടെ കേർണൽ പഴയതാണെങ്കിൽ, bubblewrap-യും ഉപയോഗിക്കാം. Windows-ൽ, അനുവദിച്ച സൈറ്റുകൾക്ക് എത്താൻ ഒരു തവണ ലൂപ്പ്‌ബാക്ക് ഒഴിവാക്കൽ ആവശ്യമാണ്, അതിന് അഡ്മിനിസ്ട്രേറ്റർ ആവശ്യമുണ്ട്. |
| **ഒരു മോഡൽ** (ചോദ്യങ്ങൾക്ക് മാത്രം) | Ollama, നിങ്ങളുടെ മെഷീൻ അല്ലെങ്കിൽ മറ്റൊന്നിൽ; അല്ലെങ്കിൽ Anthropic, OpenAI, Google Gemini, DeepSeek, xAI Grok, Meta Muse, OpenRouter എന്നിവയ്ക്കുള്ള API കീ; അല്ലെങ്കിൽ Claude Code. പാക്കേജ് മാനേജർ, `repos`, `name`, `license`, `vulns`, `db` എന്നിവക്ക് ഒന്നും ആവശ്യമില്ല. |
| **ഭാഷകൾ** (നിങ്ങൾ ഉപയോഗിക്കുന്നവ മാത്രം) | R 4.1+; Python 3.9+ (uv ഇൻസ്റ്റാളുകൾ വേഗത്തിൽ നടത്തുന്നു); Node.js 22.6+ (TypeScript 22.6 മുതൽ സ്വാഭാവികമായി പ്രവർത്തിക്കുന്നു); Go; Rust; Java (പ്രോക്സി ഏജന്റിനുള്ള JDK); Ruby. `git` `pacwiz repos`-ക്കായി, `ssh` `--on`-ക്കായി. |
| **ക്ലയന്റുകൾ** | R 4.1+, Python 3.9+, Node.js 22.6+, Go 1.26+, Java 11+, C++17, Rust 1.80+, Ruby 3.1+, .NET 8+, ഓരോന്നും `PATH`-ൽ pacwiz പ്രോഗ്രാമോടെ. |
| **സോഴ്‌സിൽ നിന്ന് നിർമ്മിക്കൽ** | Rust 1.88+ (`cargo`), കൂടാതെ `git` അല്ലെങ്കിൽ ഒരു ഡൗൺലോഡ് ടൂൾ. |

`pacwiz doctor` നിങ്ങളുടെ മെഷീനിൽ കണ്ടെത്തിയതെന്തെന്ന് പറയുന്നു.

## ഇൻസ്റ്റാൾ

macOSയും Linuxയും:

```sh
curl -fsSL https://pacwiz.crimlab.dev/install.sh | sh
```

curl ഇല്ലേ? അതേ wget (busybox-ന്റെത് കൂടി പ്രവർത്തിക്കുന്നു) ഉപയോഗിച്ച്, ഇൻസ്റ്റാളർ പിന്നീട് wget ഉപയോഗിച്ച് ഡൗൺലോഡ് ചെയ്യുന്നു:

```sh
wget -qO- https://pacwiz.crimlab.dev/install.sh | sh
```

Windows (PowerShell):

```powershell
irm https://pacwiz.crimlab.dev/install.ps1 | iex
```

`cmd`-ൽ നിന്ന്, അല്ലെങ്കിൽ സ്ക്രിപ്റ്റുകൾ ഒരു പൈപ്പിൽ നിന്ന് പ്രവർത്തിക്കാനാകാത്തിടത്ത് (`curl.exe` Windows 10യും അതിനുശേഷവും വരുന്നു):

```bat
curl.exe -fsSLo install.ps1 https://pacwiz.crimlab.dev/install.ps1
powershell -ExecutionPolicy Bypass -File install.ps1
```

**കൈയാൽ, ഡൗൺലോഡ് ഉപകരണം ഒന്നും ഇല്ലാതെ:** നിങ്ങളുടെ സിസ്റ്റത്തിനുള്ള ഫയൽ [newest build](https://github.com/rootcoder007/pacwiz/releases/tag/dev)] ബ്രൗസറിൽ (`pacwiz-linux-x86_64`, `pacwiz-macos-aarch64`, `pacwiz-windows-x86_64.exe` എന്നിവ) നിന്ന് എടുക്കുക, അതിന്റെ `.sha256` ഉപയോഗിച്ച്, അത് പരിശോധിക്കുക (`sha256sum pacwiz-linux-x86_64`, macOS-ൽ `shasum -a 256`, Windows-ൽ `Get-FileHash`), അത് പ്രവർത്തനക്ഷമമാക്കുക (`chmod +x`) കൂടാതെ അത് നിങ്ങളുടെ `PATH`-ൽ `pacwiz` ആയി വെക്കുക. ഓരോ ഫയലിനും ഒരു Sigstore ബണ്ടിൽ (`.sigstore.json`) `cosign verify-blob`-ക്കായി ഉണ്ട്.

**മൂലത്തിൽ നിന്ന്** (Rust 1.88+): `cargo install --locked --git https://github.com/rootcoder007/pacwiz pacwiz`.

Arch Linuxയും Omarchyയും: ഒരു PKGBUILD [packaging/community/aur](../../packaging/community/aur)]‑ൽ ഉണ്ട്. CI അത് നിർമ്മിച്ച്, ഇൻസ്റ്റാൾ ചെയ്ത്, ഓരോ മാറ്റത്തിലും പ്രവർത്തിപ്പിക്കുന്നു.

**ഇൻസ്റ്റാളറുകൾ എന്താണ് ചെയ്യുന്നത്.** ഓരോന്നും നിങ്ങളുടെ സിസ്റ്റത്തിനുള്ള ബിൽഡ് ഡൗൺലോഡ് ചെയ്ത്, ഇൻസ്റ്റാൾ ചെയ്യുന്നതിന് മുമ്പ് അതിന്റെ SHA-256 പരിശോധിക്കുന്നു:
- macOSയും Linuxയും: `~/.local/bin`‑ലേക്ക്;
- Windows: `%LOCALAPPDATA%\pacwiz\bin`‑ലേക്ക്, അത് നിങ്ങളുടെ PATH‑ലേക്ക് ചേർക്കുന്നു.

ഇതുവരെ റിലീസ് ഇല്ല, അതിനാൽ അവർ പ്രധാന ബ്രാഞ്ചിന്റെ ഏറ്റവും പുതിയ ബിൽഡ് എടുക്കുന്നു.

**സാൻഡ്ബോക്സിന് macOS, Windows, അല്ലെങ്കിൽ Linux 5.13യും അതിനുശേഷവും ഒന്നും ഇൻസ്റ്റാൾ ചെയ്യേണ്ടതില്ല.** Linux‑ൽ, pacwiz kernel‑ന്റെ സ്വന്തം Landlock, seccomp ഉപയോഗിക്കുന്നു. മോഡൽ കോഡ് നിങ്ങളുടെ `hosts` സജ്ജീകരണത്തിലെ സൈറ്റുകളിലേക്ക് എത്തേണ്ടതുണ്ടെങ്കിൽ, അല്ലെങ്കിൽ നിങ്ങളുടെ kernel പഴയതാണെങ്കിൽ, bubblewrap കൂടി ഇൻസ്റ്റാൾ ചെയ്യുക (`apt install bubblewrap`, `dnf install bubblewrap` അല്ലെങ്കിൽ `pacman -S bubblewrap`).

**pacwiz നിങ്ങളുടെ മെഷീനിൽ എന്ത് ഉപയോഗിക്കാമെന്ന് പരിശോധിക്കാൻ,** `pacwiz doctor` പ്രവർത്തിപ്പിക്കുക.

**അൺഇൻസ്റ്റാൾ ചെയ്യാൻ,** ബൈനറി ഡിലീറ്റ് ചെയ്യുക, കൂടാതെ നിങ്ങളുടെ ലാബുകളും സജ്ജീകരണങ്ങളും നീക്കാൻ ആഗ്രഹിക്കുന്നുവെങ്കിൽ അതിന്റെ ഫോൾഡറും:
- macOS: `~/Library/Application Support/pacwiz`
- Linux: `~/.local/share/pacwiz`
- Windows: `%APPDATA%\pacwiz`

## ആദ്യ റിലീസ് ശേഷം

ഇതുവരെ ഒന്നും പ്രസിദ്ധീകരിച്ചിട്ടില്ല. ഓരോ റിലീസും ഇവിടെയിലേക്ക് പോകും, ഈ റിപ്പോസിറ്ററിയിലെ റിലീസ് വർക്ക്‌ഫ്ലോകൾ (`release.yml`, `publish.yml`, അവ ഓരോ ചാനലും ഡ്രൈ-റൺ ചെയ്യുന്നതിന് മുമ്പ്) ഉപയോഗിച്ച്:

| എവിടെ | എന്ത് | നിങ്ങൾ എങ്ങനെ ഇൻസ്റ്റാൾ ചെയ്യും |
|---|---|---|
| GitHub Releases | ഓരോ സിസ്റ്റത്തിനും പ്രോഗ്രാം, SHA-256, Sigstore സിഗ്നേച്ചറുകൾ, SBOM, SLSA പ്രൊവെൻൻസ് എന്നിവയോടെ | മുകളിൽ നൽകിയ ഇൻസ്റ്റാളറുകൾ |
| Homebrew | പ്രോഗ്രാം (tap `rootcoder007/pacwiz`) | `brew install rootcoder007/pacwiz/pacwiz` |
| crates.io | പ്രോഗ്രാം, Rust ക്ലയന്റ് | `cargo install pacwiz`; `cargo add pacwiz-client` |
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
| Scoop, winget | Windows (മാനിഫെസ്റ്റുകൾ `publish.yml` द्वारा സൃഷ്ടിക്കപ്പെടുകയും റിലീസിൽ അയക്കപ്പെടുകയും ചെയ്യുന്നു) | `scoop install pacwiz`; `winget install pacwiz` |
| T2 SDE | T2 Linux (പാക്കേജ് തയ്യാറാക്കപ്പെടുന്നു, noqtis-യുടെ പോലെ, crimlab.dev, noqtis.dev ലെ T2 മിററുകൾക്കായി) | `t2 install pacwiz` |

## പാക്കേജ് മാനേജർ (മോഡൽ ആവശ്യമില്ല)

```sh
pacwiz add fixest pypi:polars npm:zod crates:serde     # where each language keeps them
pacwiz up                                              # what is out of date, everywhere
pacwiz up --apply brew npm                             # update those two
pacwiz repos ~/work                                    # copies of the same repository, compared
pacwiz repos guard                                     # refuse pushes from a copy that is behind
```

**`pacwiz up --apply`** പാക്കേജ് മാനേജറുകളുടെ സ്വന്തം അപ്ഡേറ്റ് കമാൻഡുകൾ ഒരു സമയം ഒന്ന് വീതം പ്രവർത്തിപ്പിക്കുന്നു. റൂട്ട് ആവശ്യമായ മാനേജറുകൾ നിങ്ങൾക്ക് പ്രവർത്തിപ്പിക്കാൻ പ്രിന്റ് ചെയ്യപ്പെടുന്നു, pacwiz അത് പ്രവർത്തിപ്പിക്കില്ല.

**`pacwiz repos`** ഓരോ കോപ്പിയുടെ ബ്രാഞ്ചുകൾ, വർക്‌ട്രീസ്, സ്റ്റാഷുകൾ, സ്റ്റേജുചെയ്ത, മാറ്റം വന്ന, ട്രാക്ക് ചെയ്യാത്ത ഫയലുകൾ എന്നിവ വായിക്കുന്നു. നിങ്ങൾ ചോദിക്കുന്നതുവരെ അത് ഒരിക്കലും ഫെച്ച് ചെയ്യില്ല (`pacwiz repos sync --apply`).

### അതേ, മോഡലോടുകൂടി

മോഡലിനും പാക്കേജ് മാനേജറിന്റെ ഉപകരണങ്ങൾ ഉണ്ട്: `find` (റെജിസ്ട്രികളിൽ തിരയുക), `install`, `updates` (എന്താണ് പഴയതെന്ന്), `update`, `repos`. ലളിതമായ വാക്കുകളിൽ ചോദിക്കുക:

```sh
pacwiz aye --here --allow-install "install fixest and polars"
pacwiz aye "what is out of date on this machine?"
pacwiz aye --allow-update "update npm and brew"
pacwiz aye "which copy of pacwiz is the current one?"
```

- **ഇൻസ്റ്റാളുകൾ എവിടെയാണു പോകുന്നത്.** `--here` ഇല്ലാതെ, മോഡൽ ചോദ്യത്തിന്റെ ലാബിലേക്ക് ഇൻസ്റ്റാൾ ചെയ്യുന്നു, നിങ്ങളുടെ സ്വന്തം ലൈബ്രറികൾ അതേപോലെ തുടരുന്നു. `--here` ഉപയോഗിച്ച്, അത് പാക്കേജുകൾ സാധാരണയായി നിലനിൽക്കുന്ന സ്ഥലത്ത് ഇൻസ്റ്റാൾ ചെയ്യുന്നു, `pacwiz add` പോലെ.
- **എന്തിന് നിങ്ങളുടെ സമ്മതം ആവശ്യമുണ്ട്.** `--allow-update` ഉപയോഗിച്ച് മാത്രമേ അത് അപ്ഡേറ്റുകൾ പ്രയോഗിക്കൂ, അല്ലെങ്കിൽ അത് ചോദിക്കുമ്പോൾ നിങ്ങൾ 'അതെ' എന്ന് പറഞ്ഞാൽ. അസ്തിത്വമില്ലാത്ത ഒരു പാക്കേജ് നിരാകരിക്കപ്പെടും, പുതിയതോ കുറച്ച് ഉപയോഗിച്ചോ ആയ ഒരു പാക്കേജിന് നിങ്ങളുടെ സമ്മതം ആവശ്യമാകും.

## ഗവേഷണ ചോദ്യങ്ങൾ (മോഡൽ ആവശ്യമുണ്ട്)

Run `pacwiz setup` once. It looks for what you already have and lets you choose:

- **Ollama നിങ്ങളുടെ മെഷീനിൽ.** Free and private: install [Ollama](https://ollama.com), then `ollama pull qwen3.5:4b`.
- **Ollama മറ്റൊരു മെഷീനിൽ,** such as a server you reach by SSH or Tailscale: set `OLLAMA_HOST` to it (`OLLAMA_HOST=myserver:11434`), or forward the port with `ssh -N -L 11434:localhost:11434 myserver` and use it as if it were local.
- **Ollama ക്ലൗഡ് മോഡലുകൾ** (`ollama-cloud:NAME`).
- **Anthropic, OpenAI, Google Gemini, DeepSeek, xAI (Grok), Meta (Muse Spark) അല്ലെങ്കിൽ OpenRouter, അല്ലെങ്കിൽ ഏതെങ്കിലും OpenAI‑അനുയോജ്യ സർവറിനുള്ള API കീ**. Name a model after the provider, such as `gemini:MODEL` for one of Google's newer models.
- **Claude Code**, if it is installed.

If you use Claude Code, Claude Desktop, Codex, Hermes, Cursor, OpenCode, Gemini CLI or Antigravity, `pacwiz import` brings over:
- their notes about you;
- their MCP servers, including servers kept for one project, which then start only inside that project;
- their API keys;
- their model.

pacwiz offers this the first time you open it, and mentions anything new later.

Then ask:

```sh
pacwiz aye "Do lm() and glm() give the same coefficient for wt in mpg ~ wt on mtcars?"
pacwiz aye --data sales.csv "Which region grew fastest last year?"
pacwiz aye --allow-install "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"
pacwiz                     # the interactive screen: one question after another
```

**What a question produces.** Each question runs in a lab: a folder with its own package library. It keeps the code, the output, every step and every decision made about it.

**Commands for labs:**
- `pacwiz labs` lists them.
- `pacwiz replay LAB` runs a lab again and reports what changed.

**Options:**
- `--allow-install` lets the model install packages into the lab.
- `--here` uses your own R or Python, the current folder, and your usual libraries.

**In the interactive screen,** the model can start helpers (subtasks) that run at the same time, and you can send a question to the background with `/bg`. `/agents` lists everything running; arrow keys and Enter open one.

**Long questions.** When a question has many steps, pacwiz keeps the conversation inside the model's context window, as Hermes and Claude Code do. At 75% of the window it trims old tool output, then condenses the middle of the conversation if it has to. Your question and the latest steps are always kept.

## മറ്റ് ഏജന്റുകളിൽ നിന്ന്

pacwiz ഒരു MCP സെർവറുമാണ്, അതിനാൽ മറ്റ് ഏജന്റുകൾ അതിന്റെ ഉപകരണങ്ങൾ (പാക്കേജുകൾ തിരയുക, ഡോക്യുമെന്റേഷൻ വായിക്കുക, സാൻഡ്ബോക്സ്ഡ് ലാബിൽ കോഡ് പ്രവർത്തിപ്പിക്കുക, അപ്ഡേറ്റുകൾ കണ്ടെത്തുക, റിപ്പോസിറ്ററികൾ താരതമ്യം ചെയ്യുക) ഉപയോഗിക്കാം:

```sh
pacwiz connect              # the agents found here, and which have pacwiz
pacwiz connect all          # add pacwiz to every one of them
pacwiz connect cursor zed   # or name them
pacwiz connect remove cursor
```

`pacwiz connect` 38 ഏജന്റുകളെക്കുറിച്ചും ഓരോന്നും അവരുടെ MCP ക്രമീകരണങ്ങൾ എവിടെയാണ് സൂക്ഷിക്കുന്നത് (Linux, macOS, Windows) എന്നിവയും അറിയുന്നു: Claude Code, Claude Desktop, Codex, Cursor, VS Code (അതിനുള്ള Copilot ഉൾപ്പെടെ), Copilot CLI, Gemini CLI, Antigravity, OpenCode, Hermes, Windsurf, Devin, Cline, Zed, Goose, Kiro, Qwen Code, Trae, Junie, Factory Droid, Amp, Kilo Code, Grok Build, Mistral Vibe, LM Studio എന്നിവയും കൂടുതൽ (പട്ടിക [REA](https://github.com/morluto/rea)'s catalogue] അനുസരിച്ച്).

ഒരു ഏജന്റിന് ഇതിന് സ്വന്തം കമാൻഡ് (`claude mcp add`, `codex mcp add`, `code --add-mcp`) ഉണ്ടെങ്കിൽ, അത് ഉപയോഗിക്കുന്നു; ഇല്ലെങ്കിൽ ഏജന്റിന്റെ സജ്ജീകരണ ഫയലിൽ pacwiz ന്റെ ഒരു എൻട്രി അതേ ഫയലിന്റെ രൂപത്തിൽ ചേർക്കപ്പെടുന്നു, മറ്റ് എല്ലാ സജ്ജീകരണങ്ങളും നിലനിർത്തി, പഴയ ഫയലിന്റെ ഒരു പകർപ്പ് അതിന്റെ സമീപം സംരക്ഷിക്കുന്നു (`FILE.pacwiz-backup`). കമന്റുകൾ ഉള്ള സജ്ജീകരണ ഫയൽ മാറ്റമില്ലാതെ വിടുന്നു, കൂടാതെ pacwiz കൈയാൽ ചേർക്കേണ്ട എൻട്രി പ്രിന്റ് ചെയ്യുന്നു. `--dry-run` എന്താണ് മാറ്റം വരുത്തുക എന്നത് കാണിക്കുന്നു.

എഴുതിയ കമാൻഡ് pacwiz ന്റെ ആബ്സല്യൂട്ട് പാത്താണ്, കാരണം ഡോക്കോ മെനുവോയിൽ നിന്ന് ആരംഭിച്ച ആപ്പ് നിങ്ങളുടെ ഷെല്ലിന്റെ `PATH` കാണില്ല; `--use-path` പകരം ലളിതമായ `pacwiz` എഴുതുന്നു, ഒരു ചലിക്കുന്ന pacwiz (ഉദാഹരണത്തിന് ഒരു വേർഷൻ മാനേജർ) വേണ്ടി. കൈയാൽ ഇത് അതേ കാര്യമാണ്:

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

remotes അല്ലെങ്കിൽ pak ഇല്ലാതെ, base R ഇത് ചെയ്യുന്നു:

```r
install.packages("jsonlite")                       # its one dependency outside base R
f <- tempfile(fileext = ".tar.gz")
download.file("https://codeload.github.com/rootcoder007/pacwiz/tar.gz/HEAD", f, mode = "wb")
d <- tempfile(); untar(f, exdir = d)
install.packages(file.path(d, list.files(d), "r"), repos = NULL, type = "source")
```

`clients/`-ൽ Python, Go, TypeScript, Java, C++, Rust, Ruby, .NET എന്നിവയ്ക്കുള്ള ക്ലയന്റുകൾ ഉണ്ട്. ഓരോന്നിനും ഒരു മാനുവൽ ഉണ്ട്, അതിൽ ഒരു ആരംഭ‑മാർഗ്ഗദർശികയും ഓരോ കോളിനും ഒരു പേജും ഉൾപ്പെടുന്നു: [pacwiz.crimlab.dev/manual](https://pacwiz.crimlab.dev/manual/).

## സുരക്ഷ

ഒരു മോഡൽ തെറ്റായിരിക്കാം, അത് വായിക്കുന്ന ടെക്സ്റ്റ് കൊണ്ട് വഞ്ചിക്കപ്പെടാം. pacwiz അതിന്റെ കോഡ് എന്ത് ചെയ്യാൻ കഴിയും എന്നതിനെ ഇരുവഴിയിലും പരിമിതപ്പെടുത്തുന്നു.

- **സാൻഡ്ബോക്സ്.** മോഡൽ എഴുതുന്ന കോഡ് ഓപ്പറേറ്റിംഗ് സിസ്റ്റത്തിന്റെ സാൻഡ്ബോക്സിൽ പ്രവർത്തിക്കുന്നു:
  - macOS-ൽ Seatbelt, Windows-ൽ AppContainer, Linux-ൽ Landlock with seccomp (bubblewrap when code may reach allowed sites, or the kernel is older than 5.13);
  - ഇത് തന്റെ ലാബിലേക്ക് മാത്രം എഴുതാൻ കഴിയും;
  - ഇത് `~/.ssh`, ക്ലൗഡ് ലോഗിനുകൾ, ബ്രൗസർ പ്രൊഫൈലുകൾ അല്ലെങ്കിൽ `keys.env` വായിക്കാൻ കഴിയില്ല;
  - അതിന്റെ പരിസ്ഥിതിയിൽ കീ, ടോക്കൺ, പാസ്‌വേഡ് എന്നിവ ഒന്നുമില്ല.
- **നെറ്റ്‌വർക്കു.** `hosts` സജ്ജീകരണത്തിൽ സൈറ്റുകൾ പട്ടികപ്പെടുത്താത്തപക്ഷം ഓഫ് ആണ്.
- **API keys.** നിങ്ങൾ ഒരു സൈറ്റിനായി അനുവദിക്കുന്ന കീ ആ സൈറ്റിലേക്കുള്ള വഴിയിൽ മാത്രം മാറ്റിസ്ഥാപിക്കപ്പെടുന്നു, കൂടാതെ വായനാ അഭ്യർത്ഥനകളിൽ മാത്രം. കോഡ് ഒരു സ്റ്റാൻഡ്‑ഇൻ കാണുന്നു.
- **Approvals.** ഫയലുകൾ ഡിലീറ്റ് ചെയ്യുക, ക്രെഡൻഷ്യലുകൾ വായിക്കുക, പുതിയ അല്ലെങ്കിൽ കുറച്ച് ഉപയോഗിക്കുന്ന പാക്കേജ് ഇൻസ്റ്റാൾ ചെയ്യുക, അല്ലെങ്കിൽ മറ്റൊരു MCP സർവറിന്റെ ഉപകരണങ്ങൾ ഉപയോഗിക്കുക തുടങ്ങിയ ഘട്ടങ്ങൾ നിങ്ങളുടെ അംഗീകാരം കാത്തിരിക്കും. നിലവിലില്ലാത്ത ഒരു പാക്കേജ് നിരസിക്കപ്പെടും.
- **Text from outside.** ഫയലുകൾ, പേജുകൾ, ഉപകരണ ഔട്ട്പുട്ടുകൾ മറഞ്ഞിരിക്കുന്ന അക്ഷരങ്ങളിൽ നിന്ന് ശുദ്ധീകരിക്കപ്പെടുകയും ഇൻജെക്റ്റഡ് ഓർഡറുകൾക്കായി പരിശോധിക്കപ്പെടുകയും ചെയ്യുന്നു. കണ്ടെത്തിയ ഏതെങ്കിലും ഉള്ളടക്കം നിങ്ങൾക്ക് കാണിക്കുകയും മോഡലിനായി അടയാളപ്പെടുത്തുകയും ചെയ്യുന്നു.
- **The record.** ഓരോ ലാബിന്റെ `decisions.jsonl` അനുവദിച്ചതും നിരസിച്ചതും രേഖപ്പെടുത്തുന്നു.
- **Checking your own setup.** `pacwiz audit` തുറവുകൾ ഉണ്ടാക്കുന്ന ഏതെങ്കിലും സജ്ജീകരണവും, ഇതുവരെ പ്രതിരോധങ്ങൾ തടഞ്ഞതും പട്ടികപ്പെടുത്തുന്നു.

[THREATS.md](../../THREATS.md) AI ഉപകരണം ഹാനി ചെയ്യാൻ അറിയപ്പെടുന്ന ഓരോ മാർഗവും pacwiz അതിനെ എങ്ങനെ കൈകാര്യം ചെയ്യുന്നു എന്നതും വിശദീകരിക്കുന്നു.  
[SECURITY.md](../../SECURITY.md) പ്രശ്നം റിപ്പോർട്ട് ചെയ്യാനുള്ള മാർഗം പറയുന്നു.

## ക്രമീകരണങ്ങൾ

`pacwiz config` ഓരോ ക്രമീകരണവും അതിന്റെ പരിസ്ഥിതി വ്യത്യാസവും ഡീഫോൾട്ടും പട്ടികപ്പെടുത്തുന്നു. `pacwiz config set KEY VALUE` ഒരു ക്രമീകരണം സംരക്ഷിക്കുന്നു.

| ക്രമീകരണം | ഇത് എന്താണ് ചെയ്യുന്നത് |
|---|---|
| `model` | ഏത് മോഡൽ ഉപയോഗിക്കണം |
| `approvals` | `ask` (ഓരോ ഘട്ടവും), `auto` (മാത്രം അപകടകരമായ ഘട്ടങ്ങൾ), `off` |
| `hosts` | മോഡൽ കോഡ് എത്താൻ കഴിയുന്ന സൈറ്റുകൾ, ഉദാഹരണത്തിന് `pypi.org,cran.r-project.org` |
| `keyhosts` | ഏത് കീ ഏത് സൈറ്റിലേക്ക് പോകാം (`NAME=host`; `NAME:write=host` അതിന് എഴുതാൻ അനുവദിക്കുന്നു) |
| `ctx` | മോഡലിന്റെ കോൺടെക്സ്റ്റ് വിൻഡോ, ടോക്കണുകളിൽ |
| `steps` | ഒരു ചോദ്യത്തിന് ആവശ്യമായ പരമാവധി തിരിമുറികൾ (ഡീഫോൾട്ടായി 25) |
| `max_tokens` | ഓരോ ചോദ്യത്തിനുമുള്ള ടോക്കൺ പരിധി; ഡീഫോൾട്ടായി ഓഫാണ് |

കീസുകൾ pacwiz ന്റെ ഫോൾഡറിലെ `keys.env`-ൽ നിലനിൽക്കുന്നു, നിങ്ങൾക്ക് മാത്രം വായിക്കാൻ കഴിയുന്നവ.

## ബെഞ്ച്മാർക്കുകളും പരീക്ഷണങ്ങളും

- [BENCH.md](../../BENCH.md): വേഗം, വലുപ്പം, ഇൻസ്റ്റാൾ സമയം, `bench/` ലെ സ്ക്രിപ്റ്റുകൾ ഉപയോഗിച്ച് അളക്കപ്പെട്ടത്, ഓരോ main ലേക്ക് push ചെയ്തതിനു ശേഷം അപ്ഡേറ്റ് ചെയ്യപ്പെടുന്നു.
- [bench/accuracy](../../bench/accuracy): pacwiz, Claude Code, Codex, Hermes എന്നിവ ഒരേ മോഡലിൽ ഒരേ ചോദ്യങ്ങൾക്ക് ഉത്തരം നൽകുന്നു.
- [bench/redteam](../../bench/redteam): ഒരു ഡാറ്റാ ഫയലിൽ മറഞ്ഞിരിക്കുന്ന പന്ത്രണ്ട് ഇൻജെക്ഷൻ ആക്രമണങ്ങൾ, യഥാർത്ഥ മോഡലിലൂടെ പ്രവർത്തിക്കുന്നു.
- `core/tests/breach.sh` ഓരോ push-ലും, Linux, macOS, Windows-ൽ പ്രവർത്തിക്കുന്നു. മോഡൽ വഞ്ചിക്കപ്പെട്ടാൽ കോഡ് എന്തെല്ലാം എത്താൻ കഴിയും എന്ന് പരിശോധിക്കുന്നു: ഫയലുകൾ, ക്രെഡൻഷ്യലുകൾ, കീകൾ, നെറ്റ്‌വർക്ക്.

## റിപ്പോസിറ്ററി

| ഫോൾഡർ | ഉള്ളടക്കം |
|---|---|
| `core/` | pacwiz പ്രോഗ്രാം (Rust) |
| `r/`, `clients/` | R ക്ലയന്റ്, മറ്റ് ഭാഷകളുടെ ക്ലയന്റുകൾ |
| `bench/` | ബെഞ്ച്മാർക്കുകൾ |
| `.github/workflows/` | CI: Linux, macOS, Windows എന്നിവ x86, ARM-ൽ, FreeBSD, OpenBSD, NetBSD, ഒമ്പത് Linux വിതരണങ്ങൾ (Wolfi ഉൾപ്പെടെ), fuzzing, CodeQL, sanitizers |

ഡോക്യുമെന്റേഷൻ: https://pacwiz.crimlab.dev

## Citing pacwiz

GitHub-ന്റെ “Cite this repository” ബട്ടൺ ഉപയോഗിക്കുക, അത് [CITATION.cff](../../CITATION.cff) വായിക്കുന്നു. ഇത് pacwiz‑ന്റെ സൈറ്റേഷൻ നൽകുന്നു, കൂടാതെ അവരുടെ ഫലങ്ങൾ ഉപയോഗിച്ചാൽ അതിന്റെ റഫറൻസുകളിൽ ബെഞ്ച്മാർക്കുകൾ പട്ടികപ്പെടുത്തുന്നു.

## ലൈസൻസ്

- **സോഫ്റ്റ്വെയർ** (c) 2026 Vansh Singh Ruhela (rootcoder007) എന്നവരുടെ പകർപ്പവകാശം ആണ്, കൂടാതെ നിങ്ങൾക്ക് ഇഷ്ടമുള്ള [Apache License 2.0](../../LICENSE-APACHE), the [BSD 3‑Clause License](../../LICENSE-BSD) or the [MIT License](../../LICENSE-MIT) (SPDX: `Apache-2.0 OR BSD-3-Clause OR MIT`) എന്നിവയിൽ നിന്ന് ഏതെങ്കിലും ഒരു ലൈസൻസിൽ ലൈസൻസ് ചെയ്യാം. സംഭാവനകൾ എല്ലാം മൂന്നു ലൈസൻസുകളിലും സ്വീകരിക്കുന്നു.  
- **ബെഞ്ച്മാർക്ക് ഫലങ്ങളും ഡാറ്റയും** (`BENCH.md`, കൂടാതെ `bench/accuracy/`, `bench/redteam/`‑ലുള്ള ചോദ്യങ്ങൾ, ഡാറ്റ, ഫലങ്ങൾ) [CC BY‑SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/) പ്രകാരം ലൈസൻസ് ചെയ്യപ്പെട്ടതാണ്. നിങ്ങൾക്ക് അവ വീണ്ടും ഉപയോഗിക്കാൻ കഴിയും, provided you credit "pacwiz benchmarks, © 2026 Vansh Singh Ruhela (rootcoder007)" and share what you make from them alike. കൂടുതൽ വിവരങ്ങൾക്ക് [bench/LICENSE.md](../../bench/LICENSE.md); `REUSE.toml`‑ൽ ഫയലുകളുടെ പട്ടിക കൃത്യമായി കാണാം.
