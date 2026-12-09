<!-- languages -->
<div align="center">

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · **മലയാളം** · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md) · [Български](README_bg.md)

</div>
<!-- /languages -->

> മലയാളം: translated from [README.md](../../README.md) by a model (gpt-oss:120b-cloud) and checked by [translate.py](translate.py); README.md is the reference. <!-- source bdf8150fdd22c509 -->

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
[![OpenSSF Best Practices](https://www.bestpractices.dev/projects/17879/badge)](https://www.bestpractices.dev/projects/17879)
[![Benchmarks: CC BY-SA 4.0](https://img.shields.io/badge/benchmarks-CC%20BY--SA%204.0-555)](../../bench/LICENSE.md)

pacwiz ഏഴ് ഭാഷകളുടെ പാക്കേജുകൾ ഇൻസ്റ്റാൾ ചെയ്യുകയും അപ്ഡേറ്റ് ചെയ്യുകയും ചെയ്യുന്നു, നിങ്ങളുടെ git റിപ്പോസിറ്ററികളുടെ പകർപ്പുകൾ ട്രാക്ക് ചെയ്യുന്നു, കൂടാതെ നിങ്ങൾ ഒരു മോഡൽ നൽകുകയാണെങ്കിൽ, സാൻഡ്ബോക്സിൽ കോഡ് പ്രവർത്തിപ്പിച്ച് ഗവേഷണ ചോദ്യങ്ങൾക്ക് ഉത്തരങ്ങൾ നൽകുന്നു.

പാക്കേജ് മാനേജർ സ്വതന്ത്രമായി പ്രവർത്തിക്കുന്നു, AI ഇല്ലാതെ. ഒരു മോഡൽ ഉപയോഗിച്ച്, നിങ്ങൾക്ക് ഇത് സാധാരണ വാക്കുകളിൽ ചോദിക്കാം: ഈ പാക്കേജുകൾ ഇൻസ്റ്റാൾ ചെയ്യുക, എന്താണ് പഴയതെന്ന്, ഈ മാനേജറുകൾ അപ്ഡേറ്റ് ചെയ്യുക.

## റിപ്പോസിറ്ററി വ്യാപനം, കൂടാതെ pacwiz അതിനെക്കുറിച്ച് എന്താണ് ചെയ്യുന്നത്

കോഡിംഗ് ഏജന്റുകൾ സ്വതന്ത്രമായി ക്ലോൺ ചെയ്യുകയും, പകർപ്പുകൾ സൃഷ്ടിക്കുകയും, വർക്ക്‌ട്രീസ് ചേർക്കുകയും ചെയ്യുന്നു, അതേ പ്രോജക്റ്റ് പല ഫോൾഡറുകളിലും നിരവധി മെഷീനുകളിലും അവസാനിക്കുന്നു. pacwiz വികസിപ്പിച്ചിരിക്കുന്ന ലാപ്ടോപ്പിൽ, `pacwiz repos` കണ്ടെത്തി, 2026-12-09 ന്:

| | |
|---|---|
| പ്രോജക്റ്റുകൾ | 49 |
| അവയുടെ പകർപ്പുകൾ (ക്ലോൺകൾ, പകർന്ന ഫോൾഡറുകൾ, വർക്ക്‌ട്രീസ്) | 258 |
| വർക്ക്‌ട്രീസ് | 151 |
| ഒരു പ്രോജക്റ്റിന്റെ ഏറ്റവും കൂടുതൽ പകർപ്പുകൾ | 60 |
| പുഷ് ചെയ്യാത്ത കമ്മിറ്റുകൾ ഉള്ള പകർപ്പുകൾ | 104 |
| റിമോട്ട് പിന്നിൽ ഉള്ള പകർപ്പുകൾ | 128 |
| അധിക പകർപ്പുകൾ, പ്രധാനതിൽ ഇല്ലാത്ത ഒന്നുമില്ലാത്തവ | 83 |

പിന്നിൽ ഉള്ള ഒരു പകർപ്പിൽ ചെയ്ത ജോലി, പുഷ് ചെയ്യുമ്പോൾ GitHub-ലുള്ള നിലവിലുള്ള ജോലിയെ തിരിച്ചു മാറ്റാൻ കഴിയും; അധിക പകർപ്പിൽ വിട്ടു പോകുന്ന ജോലി എളുപ്പത്തിൽ നഷ്ടമാകാം. pacwiz ഇത് കൈവശം വെക്കുന്നു:

- `pacwiz repos` ഓരോ പകർപ്പും അതിന്റെ ആദ്യ കമ്മിറ്റിന്റെ അടിസ്ഥാനത്തിൽ ഗ്രൂപ്പ് ചെയ്യുന്നു, പ്രധാനതിനെ പേരിടുന്നു, കൂടാതെ ഓരോന്നും നിലവിലുള്ളതോ, പിന്നിലോ, പുഷ് ചെയ്യാത്ത കമ്മിറ്റുകൾ അല്ലെങ്കിൽ മാറ്റം വന്ന ഫയലുകൾ ഉള്ളതോ, അല്ലെങ്കിൽ അധികമാണോ എന്ന് പറയുന്നു.
- `pacwiz repos check --push` പുഷ് ചെയ്യാൻ അപകടകരമായ ഒരു പകർപ്പിൽ 1 എക്സിറ്റ് ചെയ്യുന്നു, കൂടാതെ `pacwiz repos guard` ആ പരിശോധനയെ പ്രീ‑പുഷ് ഹുക്കായി ഇൻസ്റ്റാൾ ചെയ്യുന്നു; `pacwiz repos check hook` Claude Code ഹുക്കിനും അതേ രീതിയാണ്, അതിനാൽ ഏജന്റ് പഴയ പകർപ്പിൽ നിന്ന് പുഷ് ചെയ്യുന്നതിന് മുമ്പ് നിർത്തപ്പെടുന്നു.
- `pacwiz repos sync --apply` പ്രധാന പകർപ്പുകൾക്ക് ഫാസ്റ്റ്‑ഫോർവേഡ് ചെയ്യുന്നു; `pacwiz repos tidy --apply` അധിക പകർപ്പുകൾക്ക് ഒരു അടിത്തറയിലേക്ക് മാറ്റി, ഒരിക്കലും ഡിലീറ്റ് ചെയ്യില്ല.
- `pacwiz repos --on laptop,server` മെഷീനുകൾക്കിടയിൽ, ssh വഴി, അതേ പ്രവർത്തനം ചെയ്യുന്നു.
- മോഡലിന് ഇത് `repos` ഉപകരണമെന്ന നിലയിൽ ഉണ്ട്, യഥാർത്ഥ റിപ്പോസിറ്ററി ഏത് ഫോൾഡറാണെന്ന് ഉറപ്പില്ലാത്തപ്പോൾ കമ്മിറ്റ് ചെയ്യുന്നതോ പുഷ് ചെയ്യുന്നതോ മുമ്പ് ഇത് വിളിക്കുന്നു.

## ഉപയോഗങ്ങൾ

- **ഒരു പ്രോജക്റ്റ് ഒരേ സമയം പല ഭാഷകളിലും സജ്ജമാക്കുക.** `pacwiz add fixest pypi:polars npm:typescript` ഓരോ പാക്കേജും അതിന്റെ സ്വന്തം ഭാഷ പ്രതീക്ഷിക്കുന്ന സ്ഥലത്ത്, അതിന്റെ ആശ്രിതങ്ങളോടുകൂടി ഇൻസ്റ്റാൾ ചെയ്യുന്നു.
- **പൂർണ്ണമായ ഒരു മെഷീൻ അപ്‌ഡേറ്റ്‌ ആയി നിലനിർത്തുക.** `pacwiz up` അത് അറിയുന്ന 24 പാക്കേജ് മാനേജറുകൾക്ക് എന്താണ് പഴയതെന്ന് ചോദിക്കുന്നു (Homebrew, apt, apk, npm, uv, cargo, R, winget, Scoop എന്നിവ ഉൾപ്പെടെ), കൂടാതെ ഏതെങ്കിലും മാനേജർ ട്രാക്ക് ചെയ്യാത്ത git ക്ലോണുകളും GitHub ഇൻസ്റ്റാളുകളും പരിശോധിക്കുന്നു. `pacwiz up --apply` അവയെ അപ്‌ഡേറ്റ് ചെയ്യുന്നു.
- **റിപ്പോസിറ്ററിയുടെ തെറ്റായ കോപ്പിയിൽ പ്രവർത്തിക്കുന്നത് നിർത്തുക.** ഒരേ പ്രോജക്റ്റ് പല സ്ഥലങ്ങളിലും ക്ലോൺ ചെയ്തിരിക്കുമ്പോൾ, `pacwiz repos` ഏത് കോപ്പി നിലവിലുള്ളതാണെന്നും, ഏത് പിന്നിലാണെന്നും, അല്ലെങ്കിൽ പുഷ് ചെയ്യാത്ത പ്രവർത്തനം ഉള്ളതാണെന്നും പറയുന്നു. `pacwiz repos guard` പഴയ കോപ്പിയിൽ നിന്ന് പുഷ് ചെയ്യുന്നത് തടയുന്ന ഒരു പരിശോധന ചേർക്കുന്നു. `pacwiz repos --on laptop,server` ssh വഴി പല മെഷീനുകളിലുമുള്ള കോപ്പികളെ താരതമ്യം ചെയ്ത് ഏത് മെഷീനിൽ ഏറ്റവും പുതിയതാണെന്ന് പറയുന്നു.
- **യഥാർത്ഥ കോഡോടെ ഒരു സ്ഥിതിവിവരവാദം പരിശോധിക്കുക.** `pacwiz aye "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"` മോഡൽ ഇരുവരും പ്രവർത്തിപ്പിച്ച് സംഖ്യകളും അവ സൃഷ്ടിച്ച കോഡും നൽകി ഉത്തരം നൽകുന്നു. ഓരോ ഘട്ടവും സംരക്ഷിക്കപ്പെടുന്നു, കൂടാതെ `pacwiz replay` പാക്കേജ് അപ്‌ഡേറ്റ് ശേഷം അത് വീണ്ടും പ്രവർത്തിപ്പിച്ച് എന്താണ് മാറിയതെന്ന് കാണിക്കുന്നു.
- **ഉത്തരം മാത്രം അല്ല, അവലോകകനു പരിസ്ഥിതി കൈമാറുക.** `pacwiz export LAB` ഒരു ചോദ്യത്തിന്റെ ഓരോ ഘട്ടവും ലോഡ് ചെയ്തതെന്തെന്ന്, കൃത്യമായ പതിപ്പുകളിൽ (`renv.lock`, `requirements.txt`, `package.json`), ഘട്ടങ്ങളേയും, `run.sh`, കൂടാതെ Dockerfile-ഉം എഴുതുന്നു, അതിനാൽ ഫലം pacwiz ഇല്ലാതെ വീണ്ടും നിർമ്മിക്കുകയും പ്രവർത്തിപ്പിക്കുകയും ചെയ്യാം.
- **മോഡലിന് നിങ്ങളുടെ മെഷീൻ കൈമാറാതെ ഒരു ഡാറ്റാ ഫയൽ വിശകലനം ചെയ്യുക.** `pacwiz aye --data survey.csv "..."` മോഡലിന്റെ കോഡ് സാൻഡ്ബോക്സിൽ പ്രവർത്തിപ്പിക്കുന്നു: അത് സ്വന്തം ലാബിൽ മാത്രം എഴുതുന്നു, നിങ്ങളുടെ ക്രെഡൻഷ്യലുകൾ വായിക്കാൻ കഴിയില്ല, നിങ്ങൾ അനുവദിക്കാത്ത ഏതെങ്കിലും വെബ്സൈറ്റിലേക്ക് എത്തില്ല.
- **പ്രസിദ്ധീകരിക്കുന്നതിന് മുമ്പ് ഒരു പേര് പരിശോധിക്കുക.** `pacwiz name mylib` ഒരുമിച്ച് 33 രജിസ്ട്രികളും വിതരണങ്ങളും (crates.io, PyPI, npm, CRAN, Bioconductor, Maven Central, conda-forge, Homebrew, Debian, Fedora, Arch, AUR, Nixpkgs, Docker Hub, GitHub എന്നിവ) ചോദിച്ച് പേര് എവിടെ എടുത്തിട്ടുണ്ടെന്നും എവിടെ ലഭ്യമാണെന്നും പറയുന്നു. മറുപടി നൽകാത്ത രജിസ്ട്രി അതുപോലെ റിപ്പോർട്ട് ചെയ്യപ്പെടും, സ്വതന്ത്രമായി റിപ്പോർട്ട് ചെയ്യില്ല.
- **ഏതെങ്കിലും ഡാറ്റാബേസ് വായിക്കുക.** `pacwiz db TARGET` SQLite, PostgreSQL, MySQL, MariaDB, SQL Server, Oracle, ClickHouse, MongoDB, Redis, DuckDB, Parquet/CSV/JSON ഫയലുകൾ, ArcticDB എന്നിവയുടെ പട്ടിക, വിവരണം, ക്വറി എന്നിവ ഓരോന്നും സ്വന്തം ഡ്രൈവർ വഴി, വായന-മാത്രം, സാൻഡ്ബോക്സിൽ നടത്തുന്നു; മോഡൽ db ടൂൾ പോലെ തന്നെ ഡാറ്റ ലഭിക്കുന്നു. DuckDB, അവരുടെ ഡ്രൈവർ ഇൻസ്റ്റാൾ ചെയ്യാൻ കഴിയാത്തപ്പോൾ PostgreSQL, MySQL എന്നിവയുടെ സ്ഥാനത്ത് പ്രവർത്തിക്കുന്നു.
- **നിങ്ങളുടെ എഡിറ്ററിൽ നിന്ന് ഇത് ഉപയോഗിക്കുക.** `pacwiz editor install nvim` Neovim-ലേക്ക് :Pacwiz (തിരഞ്ഞെടുപ്പോടെ ചോദിക്കുക), :PacwizRun (സാൻഡ്ബോക്സ്ഡ് ലാബിലെ ബഫർ) എന്നിവയും റിപ്പോർട്ടുകളും ചേർക്കുന്നു; `pacwiz editor install obsidian VAULT` Obsidian നോട്ടിന് pacwiz ചോദിക്കാനും അതിന്റെ കോഡ് ബ്ലോക്കുകൾ പ്രവർത്തിപ്പിക്കാനും, ഉത്തരങ്ങൾ നോട്ടിൽ സംരക്ഷിക്കാനും അനുവദിക്കുന്നു.
- **നിങ്ങൾ വിതരണം ചെയ്യുന്നതിന് മുമ്പ് അറിയപ്പെട്ട സുരക്ഷാ ദുർബലതകൾ പരിഹരിക്കുക.** `pacwiz vulns` എല്ലാ ആശ്രിതങ്ങളെയും (Rust, npm, R, Python, Go) OSV.dev-നോട് താരതമ്യം ചെയ്യുന്നു, ഇത് GitHub ഉപദേശങ്ങൾ, NVD-യുടെ CVE-കൾ, ഓരോ ഇക്കോസിസ്റ്റത്തിന്റെ സ്വന്തം ഡാറ്റാബേസ് എന്നിവ ശേഖരിക്കുന്നു, കൂടാതെ ഓരോന്നിനും അതിന്റെ CVE, ഗുരുത്വം, CWE, ആക്രമിക്കാരന് കോഡ് പ്രവർത്തിപ്പിക്കാൻ (RCE) അനുവദിക്കുന്നുണ്ടോ, അത് പരിഹരിക്കുന്ന പതിപ്പ് എന്നിവ റിപ്പോർട്ട് ചെയ്യുന്നു. `pacwiz vulns --fix` ആ പതിപ്പുകൾ പ്രോജക്റ്റിന്റെ സ്വന്തം ഉപകരണങ്ങളാൽ (പ്രോജക്റ്റിന്റെ പരിസ്ഥിതിയിൽ, നിങ്ങളുടെ സിസ്റ്റത്തിൽ ഒരിക്കലും ഇല്ല) ഇൻസ്റ്റാൾ ചെയ്യുകയും, ഒന്നും ശേഷിക്കാത്തവരെ വരെ വീണ്ടും പരിശോധിക്കുകയും ചെയ്യുന്നു. ഒന്നെങ്കിലും ശേഷിച്ചിരിക്കുമ്പോൾ അത് നോൺ-സീറോ ആയി പുറപ്പെടുന്നു, അതിനാൽ CI അതിനെ ഗേറ്റ് ചെയ്യാം; മോഡലിന് ഇത് vulns ടൂൾ ആയി ലഭ്യമാണ്. “Known” എന്നത് പ്രസിദ്ധീകരിച്ചതാണ് അർത്ഥം: ആരും റിപ്പോർട്ട് ചെയ്യാത്ത ഒരു ദുർബലത ഏതെങ്കിലും ഡാറ്റാബേസിലും ഇല്ല.
- **നിങ്ങൾ ആശ്രയിക്കുന്ന ലൈസൻസുകൾ പരിശോധിക്കുക.** `pacwiz license` ഓരോ ആശ്രിതവും (Rust, npm, R, Python) ഏത് ലൈസൻസിന്റെ കീഴിലാണ് എന്നത് വായിക്കുന്നു, നിങ്ങളുടെ ലൈസൻസിനോട് പൊരുത്തപ്പെടുന്നവ, മുഴുവൻ പ്രോഗ്രാമിനെ GPL കീഴിലേക്ക് കൊണ്ടുവരുന്നവ, സംഘർഷം സൃഷ്ടിക്കുന്നവ, നിങ്ങൾക്ക് സ്വീകരിക്കാവുന്ന ലൈസൻസുകൾ എന്നിവ പറയുന്നു; `pacwiz license Apache-2.0 in GPL-2.0-only` ഒരു ചോദ്യത്തിന് ഉത്തരം നൽകുന്നു. സംഘർഷം ഉണ്ടായാൽ നോൺ-സീറോ ആയി പുറപ്പെടുന്നു, അതിനാൽ CI അതിനെ ഗേറ്റ് ചെയ്യാം. ഇത് ലൈസൻസ് പേരുകൾ മാത്രം വായിക്കുന്നു, ടെക്സ്റ്റുകൾ അല്ല: ഇത് ചോദ്യങ്ങൾ കണ്ടെത്തുന്നു, നിയമോപദേശം അല്ല.
- **മറ്റു ഏജന്റുകൾക്ക് അതേ ഉപകരണങ്ങൾ സുരക്ഷിതമായി നൽകുക.** `pacwiz serve` pacwiz-ന്റെ ഉപകരണങ്ങൾ Claude Code, Codex, Cursor, ഏതെങ്കിലും MCP ക്ലയന്റുകൾക്ക് ഒരേ സാൻഡ്ബോക്സും പുറം ടെക്സ്റ്റിനുള്ള ഒരേ പരിശോധനകളും സഹിതം നൽകുന്നു. മറുവശത്ത്, `pacwiz mcp add rea` pacwiz-ന്റെ മോഡലിന് [REA](https://github.com/morluto/rea)'s reverse-engineering tools]യും, `pacwiz mcp add sculta` [Sculta](https://github.com/wrong-nebula/sculta)'s 3D modelling]യും നൽകുന്നു; ഏതെങ്കിലും MCP സർവറിനും അതേ രീതിയിൽ ചേർക്കാം.

## ആവശ്യകതകൾ

| | |
|---|---|
| **Systems** | Linux (x86_64, aarch64; glibc അല്ലെങ്കിൽ musl), macOS (Apple silicon, Intel), Windows (x86_64, arm64): തയ്യാറായി നിർമ്മിച്ചിരിക്കുന്നു. FreeBSD, OpenBSD, NetBSD: ഇൻസ്റ്റാളറിലൂടെ സോഴ്‌സിൽ നിന്ന് നിർമ്മിച്ചിരിക്കുന്നു (CI ബിൽഡുകളും മൂന്ന് സിസ്റ്റങ്ങളും ടെസ്റ്റ് ചെയ്യുന്നു). |
| **Sandbox** | macOS (Seatbelt), Windows (AppContainer) അല്ലെങ്കിൽ Linux 5.13 കൂടിയതിൽ (Landlock and seccomp) എന്തും ഇൻസ്റ്റാൾ ചെയ്യേണ്ടതില്ല. Linux-ൽ, നിങ്ങളുടെ `hosts` സജ്ജീകരണത്തിലെ സൈറ്റുകൾക്ക് മോഡൽ കോഡ് എത്തേണ്ടതുണ്ടെങ്കിൽ, അല്ലെങ്കിൽ നിങ്ങളുടെ കേർണൽ പഴയതാണെങ്കിൽ bubblewrap-യും ഉപയോഗിക്കാം. Windows-ൽ, അനുവദിച്ച സൈറ്റുകൾക്ക് എത്താൻ ഒരു തവണ ലൂപ്പ്ബാക്ക് ഒഴിവാക്കൽ ആവശ്യമുണ്ട്, അതിന് അഡ്മിനിസ്ട്രേറ്റർ ആവശ്യമാണ്. |
| **A model** (only for questions) | Ollama, നിങ്ങളുടെ മെഷീനിലോ മറ്റൊന്നിലോ; അല്ലെങ്കിൽ Anthropic, OpenAI, Google Gemini, DeepSeek, xAI Grok, Meta Muse അല്ലെങ്കിൽ OpenRouter എന്നിവയുടെ API കീ; അല്ലെങ്കിൽ Claude Code. പാക്കേജ് മാനേജർ, `repos`, `name`, `license`, `vulns`, `db` എന്നിവക്ക് ഒന്നും ആവശ്യമില്ല. |
| **Languages** (only those you use) | R 4.1+; Python 3.9+ (uv ഇൻസ്റ്റാളുകൾ വേഗത്തിൽ നടത്തുന്നു); Node.js 22.6+ (TypeScript 22.6 മുതൽ സ്വാഭാവികമായി പ്രവർത്തിക്കുന്നു); Go; Rust; Java (പ്രോക്സി ഏജന്റിനായി ഒരു JDK); Ruby. `git` `pacwiz repos`-ക്കായി, `ssh` `--on`-ക്കായി. |
| **Clients** | R 4.1+, Python 3.9+, Node.js 22.6+, Go 1.26+, Java 11+, C++17, Rust 1.80+, Ruby 3.1+, .NET 8+, ഓരോന്നും `PATH`-ൽ pacwiz പ്രോഗ്രാമുമായി. |
| **Building from source** | Rust 1.88+ (`cargo`), കൂടാതെ `git` അല്ലെങ്കിൽ ഒരു ഡൗൺലോഡ് ടൂൾ. |

`pacwiz doctor` നിങ്ങളുടെ മെഷീനിൽ കണ്ടെത്തിയതെന്തെന്ന് പറയുന്നു.

## ഇൻസ്റ്റാൾ

macOS, Linux:

```sh
curl -fsSL https://pacwiz.crimlab.dev/install.sh | sh
```

curl ഇല്ലേ? അതേ wget ഉപയോഗിച്ച് (busybox-ഉം പ്രവർത്തിക്കും), പിന്നെ ഇൻസ്റ്റാളർ wget ഉപയോഗിച്ച് ഡൗൺലോഡ് ചെയ്യും:

```sh
wget -qO- https://pacwiz.crimlab.dev/install.sh | sh
```

Windows (PowerShell):

```powershell
irm https://pacwiz.crimlab.dev/install.ps1 | iex
```

`cmd`-ൽ നിന്ന്, അല്ലെങ്കിൽ സ്ക്രിപ്റ്റുകൾ പൈപ്പിൽ നിന്ന് പ്രവർത്തിക്കാത്തിടത്ത് (`curl.exe` Windows 10, അതിനുശേഷം ലഭ്യമാണ്):

```bat
curl.exe -fsSLo install.ps1 https://pacwiz.crimlab.dev/install.ps1
powershell -ExecutionPolicy Bypass -File install.ps1
```

**കൈയാൽ, ഡൗൺലോഡ് ഉപകരണം ഒന്നും ഉപയോഗിക്കാതെ:** ബ്രൗസറിൽ [newest build](https://github.com/rootcoder007/pacwiz/releases/tag/dev)] (`pacwiz-linux-x86_64`, `pacwiz-macos-aarch64`, `pacwiz-windows-x86_64.exe` തുടങ്ങിയവ) ഉപയോഗിച്ച് നിങ്ങളുടെ സിസ്റ്റത്തിനുള്ള ഫയൽ എടുത്തു, അതിന്റെ `.sha256` ഉപയോഗിച്ച്, അത് പരിശോധിക്കുക (`sha256sum pacwiz-linux-x86_64`, macOS-ൽ `shasum -a 256`, Windows-ൽ `Get-FileHash`), അത് പ്രവർത്തനക്ഷമമാക്കുക (`chmod +x`) കൂടാതെ അത് നിങ്ങളുടെ `PATH`-ൽ `pacwiz` ആയി വയ്ക്കുക. ഓരോ ഫയലിനും `cosign verify-blob`-ക്കായി Sigstore ബണ്ടിൽ (`.sigstore.json`) ഉണ്ട്.

**സോഴ്സിൽ നിന്ന്** (Rust 1.88+): `cargo install --locked --git https://github.com/rootcoder007/pacwiz pacwiz`.

Arch Linux, Omarchy: PKGBUILD [packaging/community/aur](../../packaging/community/aur)]‑ൽ ഉണ്ട്. CI അത് നിർമ്മിച്ച്, ഇൻസ്റ്റാൾ ചെയ്ത്, ഓരോ മാറ്റത്തിലും പ്രവർത്തിപ്പിക്കുന്നു.

**ഇൻസ്റ്റാളറുകൾ എന്താണ് ചെയ്യുന്നത്.** ഓരോന്നും നിങ്ങളുടെ സിസ്റ്റത്തിനുള്ള ബിൽഡ് ഡൗൺലോഡ് ചെയ്ത്, ഇൻസ്റ്റാൾ ചെയ്യുന്നതിന് മുമ്പ് അതിന്റെ SHA-256 പരിശോധിക്കുന്നു:
- macOS, Linux: `~/.local/bin`‑ലേക്ക്;
- Windows: `%LOCALAPPDATA%\pacwiz\bin`‑ലേക്ക്, അത് നിങ്ങളുടെ PATH‑ലേക്ക് ചേർക്കുന്നു.

ഇതുവരെ റിലീസ് ഇല്ല, അതിനാൽ അവർ പ്രധാന ബ്രാഞ്ചിന്റെ ഏറ്റവും പുതിയ ബിൽഡ് എടുത്തു.

**സാൻഡ്ബോക്സിന്** macOS, Windows, Linux 5.13 മുതൽ ഒന്നും ഇൻസ്റ്റാൾ ചെയ്യേണ്ടതില്ല. Linux‑ൽ, pacwiz kernel‑ന്റെ Landlock, seccomp ഉപയോഗിക്കുന്നു. മോഡൽ കോഡ് നിങ്ങളുടെ `hosts` സജ്ജീകരണത്തിലെ സൈറ്റുകളിലേക്ക് എത്തേണ്ടതുണ്ടെങ്കിൽ, അല്ലെങ്കിൽ നിങ്ങളുടെ kernel പഴയതാണെങ്കിൽ, bubblewrap (`apt install bubblewrap`, `dnf install bubblewrap` അല്ലെങ്കിൽ `pacman -S bubblewrap`) കൂടി ഇൻസ്റ്റാൾ ചെയ്യുക.

**pacwiz നിങ്ങളുടെ മെഷീനിൽ എന്താണ് ഉപയോഗിക്കാൻ കഴിയുന്നത് പരിശോധിക്കാൻ,** `pacwiz doctor` പ്രവർത്തിപ്പിക്കുക.

**അൺഇൻസ്റ്റാൾ ചെയ്യാൻ,** ബൈനറി ഡിലീറ്റ് ചെയ്യുക, കൂടാതെ നിങ്ങളുടെ ലാബുകളും സജ്ജീകരണങ്ങളും നീക്കാൻ ആഗ്രഹിക്കുന്നുവെങ്കിൽ അതിന്റെ ഫോൾഡറും:
- macOS: `~/Library/Application Support/pacwiz`
- Linux: `~/.local/share/pacwiz`
- Windows: `%APPDATA%\pacwiz`

## ആദ്യ റിലീസ് ശേഷം

ഇതുവരെ ഒന്നും പ്രസിദ്ധീകരിച്ചിട്ടില്ല. ഓരോ റിലീസും ഈവിടെയിലേക്ക് പോകും, ഈ റിപ്പോസിറ്ററിയിലെ റിലീസ് വർക്‌ഫ്ലോകൾ (`release.yml`, `publish.yml`, അവ ഓരോ ചാനലും ഡ്രൈ‑റൺ ചെയ്യുന്നതിന് മുമ്പ്) വഴി:

| എവിടെ | എന്ത് | എങ്ങനെ ഇൻസ്റ്റാൾ ചെയ്യാം |
|---|---|---|
| GitHub റിലീസുകൾ | ഓരോ സിസ്റ്റത്തിനും പ്രോഗ്രാം, SHA-256, Sigstore സിഗ്നേച്ചറുകൾ, SBOM, SLSA പ്രോവെൻൻസ് എന്നിവയോടെ | മുകളിൽ നൽകിയ ഇൻസ്റ്റാളറുകൾ |
| Homebrew | പ്രോഗ്രാം (tap `rootcoder007/pacwiz`) | `brew install rootcoder007/pacwiz/pacwiz` |
| crates.io | പ്രോഗ്രാം കൂടാതെ Rust ക്ലയന്റ് | `cargo install pacwiz`; `cargo add pacwiz-client` |
| PyPI | Python ക്ലയന്റ് | `pip install pacwiz` |
| npm | TypeScript ക്ലയന്റ് | `npm install pacwiz` |
| Go | Go ക്ലയന്റ് (tag `clients/go/vX.Y.Z`) | `go get github.com/rootcoder007/pacwiz/clients/go` |
| Maven Central | Java ക്ലയന്റ് | `io.github.rootcoder007:pacwiz` |
| RubyGems | Ruby ക്ലയന്റ് | `gem install pacwiz` |
| NuGet | .NET ക്ലയന്റ് | `dotnet add package Pacwiz` |
| r-universe, പിന്നെ CRAN | R ക്ലയന്റ് | `install.packages("pacwiz", repos = "https://rootcoder007.r-universe.dev")` |
| GitHub Container Registry | ഒരു Wolfi ഇമേജ് | `docker run --rm ghcr.io/rootcoder007/pacwiz` |
| AUR | Arch Linux, Omarchy | `yay -S pacwiz` |
| COPR | Fedora, EPEL | `sudo dnf copr enable rootcoder007/pacwiz && sudo dnf install pacwiz` |
| openSUSE Build Service | openSUSE, Debian, Ubuntu | build.opensuse.org‑ലെ റിപ്പോസിറ്ററി |
| Scoop, winget | Windows (മാനിഫെസ്റ്റുകൾ `publish.yml` സൃഷ്ടിച്ച് റിലീസിൽ അയക്കപ്പെടുന്നു) | `scoop install pacwiz`; `winget install pacwiz` |
| T2 SDE | T2 Linux (പാക്കേജ് തയ്യാറാക്കപ്പെടുന്നു, noqtis‑ന്റെ പോലെ, crimlab.dev, noqtis.dev‑ലെ T2 മിററുകൾക്കായി) | `t2 install pacwiz` |

## പാക്കേജ് മാനേജർ (മോഡൽ ആവശ്യമില്ല)

```sh
pacwiz add fixest pypi:polars npm:zod crates:serde     # where each language keeps them
pacwiz up                                              # what is out of date, everywhere
pacwiz up --apply brew npm                             # update those two
pacwiz repos ~/work                                    # copies of the same repository, compared
pacwiz repos guard                                     # refuse pushes from a copy that is behind
```

**`pacwiz up --apply`** പാക്കേജ് മാനേജറുകളുടെ സ്വന്തം അപ്ഡേറ്റ് കമാൻഡുകൾ ഒരു സമയം ഒന്ന് വീതം പ്രവർത്തിപ്പിക്കുന്നു. റൂട്ട് ആവശ്യമായ മാനേജറുകൾ നിങ്ങൾക്ക് പ്രവർത്തിപ്പിക്കാൻ പ്രിന്റ് ചെയ്യപ്പെടുന്നു, pacwiz അതിനെ ഒരിക്കലും പ്രവർത്തിപ്പിക്കില്ല.

**`pacwiz repos`** ഓരോ കോപ്പിയുടെ ബ്രാഞ്ചുകൾ, വർക്ക്‌ട്രീസ്, സ്റ്റാഷുകൾ, സ്റ്റേജുചെയ്ത, മാറ്റം വരുത്തിയ, ട്രാക്ക് ചെയ്യാത്ത ഫയലുകൾ വായിക്കുന്നു. നിങ്ങൾ ചോദിക്കാത്തപക്ഷം (`pacwiz repos sync --apply`) ഇത് ഒരിക്കലും ഫെച്ച് ചെയ്യില്ല.

### അതേ, മോഡലോടെ

മോഡലിനും പാക്കേജ് മാനേജറിന്റെ ഉപകരണങ്ങൾ ഉണ്ട്: `find` (റെജിസ്ട്രികൾ തിരയുക), `install`, `updates` (എന്താണ് പഴയതെന്ന്), `update` and `repos`. ലളിതമായ വാക്കുകളിൽ ചോദിക്കുക:

```sh
pacwiz aye --here --allow-install "install fixest and polars"
pacwiz aye "what is out of date on this machine?"
pacwiz aye --allow-update "update npm and brew"
pacwiz aye "which copy of pacwiz is the current one?"
```

- **ഇൻസ്റ്റാളുകൾ എവിടെയാണു പോകുന്നത്.** `--here` ഇല്ലാതെ, മോഡൽ ചോദ്യത്തിന്റെ ലാബിൽ ഇൻസ്റ്റാൾ ചെയ്യുന്നു, നിങ്ങളുടെ സ്വന്തം ലൈബ്രറികൾ അതേപോലെ നിലനിൽക്കും. `--here` ഉപയോഗിച്ച്, അത് പാക്കേജുകൾ സാധാരണയായി നിലനിൽക്കുന്ന സ്ഥലത്ത് ഇൻസ്റ്റാൾ ചെയ്യുന്നു, `pacwiz add` പോലെ.
- **എന്തിന് നിങ്ങളുടെ സമ്മതം ആവശ്യമുണ്ട്.** `--allow-update` ഉപയോഗിച്ച് മാത്രമേ അത് അപ്ഡേറ്റുകൾ പ്രയോഗിക്കൂ, അല്ലെങ്കിൽ അത് ചോദിക്കുമ്പോൾ നിങ്ങൾ ‘അതെ’ എന്ന് പറയുമ്പോൾ. നിലവിലില്ലാത്ത ഒരു പാക്കേജ് നിരസിക്കപ്പെടും, പുതിയതോ കുറച്ച് ഉപയോഗിച്ചോ ഉള്ള ഒരു പാക്കേജിന് നിങ്ങളുടെ സമ്മതം ആവശ്യമാകും.

## ഗവേഷണ ചോദ്യങ്ങൾ (മോഡൽ ആവശ്യമുണ്ട്)

`pacwiz setup` ഒരിക്കൽ പ്രവർത്തിപ്പിക്കുക. ഇത് നിങ്ങൾക്ക് ഇതിനകം ഉള്ളതിനെ കണ്ടെത്തി തിരഞ്ഞെടുക്കാൻ അനുവദിക്കുന്നു:

- **Ollama നിങ്ങളുടെ മെഷീനിൽ.** സൗജന്യവും സ്വകാര്യവുമാണ്: [Ollama](https://ollama.com) ഇൻസ്റ്റാൾ ചെയ്യുക, പിന്നെ `ollama pull qwen3.5:4b`.
- **Ollama മറ്റൊരു മെഷീനിൽ,** SSH അല്ലെങ്കിൽ Tailscale വഴി നിങ്ങൾക്ക് എത്താൻ കഴിയുന്ന ഒരു സർവറുപോലെ: `OLLAMA_HOST` അതിലേക്ക് സജ്ജമാക്കുക (`OLLAMA_HOST=myserver:11434`), അല്ലെങ്കിൽ `ssh -N -L 11434:localhost:11434 myserver` ഉപയോഗിച്ച് പോർട്ട് ഫോർവേഡ് ചെയ്ത് അത് ലോക്കലായി ഉപയോഗിക്കുന്നതുപോലെ.
- **Ollama ക്ലൗഡ് മോഡലുകൾ** (`ollama-cloud:NAME`).
- **Anthropic, OpenAI, Google Gemini, DeepSeek, xAI (Grok), Meta (Muse Spark) അല്ലെങ്കിൽ OpenRouter എന്നിവയ്ക്കുള്ള API കീ** അല്ലെങ്കിൽ ഏതെങ്കിലും OpenAI-അനുകൂല സർവർ. പ്രൊവൈഡറിന്റെ പേരിൽ ഒരു മോഡൽ നാമകരണം ചെയ്യുക, ഉദാഹരണത്തിന് Google's പുതിയ മോഡലുകളിൽ ഒന്നിനായി `gemini:MODEL`.
- **Claude Code**, അത് ഇൻസ്റ്റാൾ ചെയ്തിട്ടുണ്ടെങ്കിൽ.

നിങ്ങൾ Claude Code, Claude Desktop, Codex, Hermes, Cursor, OpenCode, Gemini CLI അല്ലെങ്കിൽ Antigravity ഉപയോഗിച്ചാൽ, `pacwiz import` ഇതു കൊണ്ടുവരും:
- അവരുടെ നിങ്ങളുടെ കുറിപ്പുകൾ;
- അവരുടെ MCP സർവറുകൾ, ഒരു പ്രോജക്റ്റിനായി സൂക്ഷിച്ചിരിക്കുന്ന സർവറുകൾ ഉൾപ്പെടെ, അത് പിന്നീട് ആ പ്രോജക്റ്റിനുള്ളിൽ മാത്രമേ ആരംഭിക്കൂ;
- അവരുടെ API കീകൾ;
- അവരുടെ മോഡൽ.

pacwiz നിങ്ങൾ അത് ആദ്യമായി തുറക്കുമ്പോൾ ഇത് നൽകുന്നു, പിന്നെ പിന്നീട് എന്തെങ്കിലും പുതിയതിനെക്കുറിച്ച് പരാമർശിക്കുന്നു.

പിന്നെ ചോദിക്കുക:

```sh
pacwiz aye "Do lm() and glm() give the same coefficient for wt in mpg ~ wt on mtcars?"
pacwiz aye --data sales.csv "Which region grew fastest last year?"
pacwiz aye --allow-install "Do fixest and plm agree on a two-way fixed effects model of Grunfeld?"
pacwiz                     # the interactive screen: one question after another
```

**ഒരു ചോദ്യത്തിന്റെ ഫലങ്ങൾ.** ഓരോ ചോദ്യവും ഒരു ലാബിൽ പ്രവർത്തിക്കുന്നു: അതിന്റെ സ്വന്തം പാക്കേജ് ലൈബ്രറിയുള്ള ഒരു ഫോൾഡർ. അത് കോഡ്, ഔട്ട്പുട്ട്, ഓരോ ഘട്ടവും അതിനെക്കുറിച്ചുള്ള എല്ലാ തീരുമാനങ്ങളും സൂക്ഷിക്കുന്നു.

**ലാബുകൾക്കുള്ള കമാൻഡുകൾ:**
- `pacwiz labs` അവയെ പട്ടികപ്പെടുത്തുന്നു.
- `pacwiz replay LAB` ലാബ് വീണ്ടും പ്രവർത്തിപ്പിച്ച് എന്താണ് മാറിയതെന്ന് റിപ്പോർട്ട് ചെയ്യുന്നു.

**ഓപ്ഷനുകൾ:**
- `--allow-install` മോഡലിന് ലാബിൽ പാക്കേജുകൾ ഇൻസ്റ്റാൾ ചെയ്യാൻ അനുവദിക്കുന്നു.
- `--here` നിങ്ങളുടെ സ്വന്തം R അല്ലെങ്കിൽ Python, നിലവിലെ ഫോൾഡർ, നിങ്ങളുടെ പതിവ് ലൈബ്രറികൾ ഉപയോഗിക്കുന്നു.

**ഇന്ററാക്ടീവ് സ്ക്രീനിൽ,** മോഡൽ ഒരേ സമയം പ്രവർത്തിക്കുന്ന സഹായികളെ (സബ്‌ടാസ്കുകൾ) ആരംഭിക്കാം, കൂടാതെ `/bg` ഉപയോഗിച്ച് ഒരു ചോദ്യത്തെ പശ്ചാത്തലത്തിലേക്ക് അയക്കാം. `/agents` എല്ലാം പ്രവർത്തിക്കുന്നവയെ പട്ടികപ്പെടുത്തുന്നു; അമ്പു കീകളും Enter-യും ഒരു ഐറ്റം തുറക്കും.

**ദീർഘ ചോദ്യങ്ങൾ.** ഒരു ചോദ്യത്തിന് നിരവധി ഘട്ടങ്ങളുണ്ടെങ്കിൽ, pacwiz മോഡലിന്റെ കോൺടെക്സ്റ്റ് വിൻഡോയുടെ അകത്ത് സംഭാഷണം നിലനിർത്തുന്നു, Hermes, Claude Code പോലെ. വിൻഡോയുടെ 75% എത്തുമ്പോൾ പഴയ ഉപകരണ ഔട്ട്പുട്ട് മുറിച്ചുവിടുന്നു, പിന്നെ ആവശ്യമെങ്കിൽ സംഭാഷണത്തിന്റെ മദ്ധ്യഭാഗം ചുരുക്കുന്നു. നിങ്ങളുടെ ചോദ്യവും ഏറ്റവും പുതിയ ഘട്ടങ്ങളും എല്ലായ്പ്പോഴും സൂക്ഷിക്കപ്പെടുന്നു.

## മറ്റ് ഏജന്റുകളിൽ നിന്ന്

pacwiz ഒരു MCP സെർവറുമാണ്, അതിനാൽ മറ്റ് ഏജന്റുകൾ അതിന്റെ ഉപകരണങ്ങൾ (പാക്കേജുകൾ തിരയുക, ഡോക്യുമെന്റേഷൻ വായിക്കുക, സാൻഡ്ബോക്സ്ഡ് ലാബിൽ കോഡ് പ്രവർത്തിപ്പിക്കുക, അപ്ഡേറ്റുകൾ കണ്ടെത്തുക, റിപ്പോസിറ്ററികൾ താരതമ്യം ചെയ്യുക) ഉപയോഗിക്കാം:

```sh
pacwiz connect              # the agents found here, and which have pacwiz
pacwiz connect all          # add pacwiz to every one of them
pacwiz connect cursor zed   # or name them
pacwiz connect remove cursor
```

`pacwiz connect` 38 ഏജന്റുകളെക്കുറിച്ചും ഓരോന്നും അവരുടെ MCP ക്രമീകരണങ്ങൾ എവിടെ സൂക്ഷിക്കുന്നു എന്നും അറിയുന്നു, Linux, macOS, Windows എന്നിവയിൽ: Claude Code, Claude Desktop, Codex, Cursor, VS Code (അതിനുള്ള Copilot ഉൾപ്പെടെ), Copilot CLI, Gemini CLI, Antigravity, OpenCode, Hermes, Windsurf, Devin, Cline, Zed, Goose, Kiro, Qwen Code, Trae, Junie, Factory Droid, Amp, Kilo Code, Grok Build, Mistral Vibe, LM Studio എന്നിവയും കൂടുതൽ (പട്ടിക [REA](https://github.com/morluto/rea)'s catalogue] അനുസരിച്ച്). ഒരു ഏജന്റിന് ഇതിന് സ്വന്തം കമാൻഡ് ഉണ്ടെങ്കിൽ (`claude mcp add`, `codex mcp add`, `code --add-mcp`), അത് ഉപയോഗിക്കുന്നു; ഇല്ലെങ്കിൽ ഏജന്റിന്റെ സജ്ജീകരണ ഫയലിൽ pacwiz ന്റെ ഒരു എൻട്രി ആ ഫയലിന്റെ സ്വന്തം രൂപത്തിൽ ചേർക്കപ്പെടുന്നു, മറ്റ് എല്ലാ ക്രമീകരണങ്ങളും നിലനിർത്തി, പഴയ ഫയലിന്റെ ഒരു പകർപ്പ് അതിന്റെ സമീപത്ത് സംരക്ഷിക്കുന്നു (`FILE.pacwiz-backup`). അഭിപ്രായങ്ങളുള്ള ഒരു സജ്ജീകരണ ഫയൽ മാറ്റമില്ലാതെ വെക്കപ്പെടുന്നു, കൂടാതെ pacwiz കൈയാൽ ചേർക്കേണ്ട എൻട്രി പ്രിന്റ് ചെയ്യുന്നു. `--dry-run` എന്താണ് മാറ്റം വരുത്തുന്നതെന്ന് കാണിക്കുന്നു.

എഴുതിയ കമാൻഡ് pacwiz ന്റെ ആബ്സല്യൂട്ട് പാത്താണ്, കാരണം ഡോക്കിലോ മെനുവിലോ നിന്ന് ആരംഭിച്ച ഒരു ആപ്പ് നിങ്ങളുടെ ഷെല്ലിന്റെ `PATH` കാണാൻ കഴിയില്ല; `--use-path` പകരം ലളിതമായ `pacwiz` എഴുതുന്നു, ഒരു pacwiz മാറുമ്പോൾ (ഉദാഹരണത്തിന് ഒരു വേർഷൻ മാനേജർ). കൈയാൽ ചെയ്യുമ്പോൾ അതേ കാര്യമാണ്:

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

`clients/`-ൽ Python, Go, TypeScript, Java, C++, Rust, Ruby, .NET എന്നിവയ്ക്കുള്ള ക്ലയന്റുകൾ ഉണ്ട്. ഓരോന്നിനും ഒരു മാനുവൽ ഉണ്ട്, അതിൽ ഒരു ആരംഭ മാർഗ്ഗദർശകവും ഓരോ കോളിനും ഒരു പേജും ഉൾപ്പെടുന്നു: [pacwiz.crimlab.dev/manual](https://pacwiz.crimlab.dev/manual/).

## സുരക്ഷ

ഒരു മോഡൽ തെറ്റായിരിക്കാം, അതിന് അത് വായിക്കുന്ന ടെക്സ്റ്റ് വഴി വഞ്ചിക്കപ്പെടാം. pacwiz അതിന്റെ കോഡ് എന്ത് ചെയ്യാൻ കഴിയും എന്നതിനെ ഇരുവിധത്തിലും പരിമിതപ്പെടുത്തുന്നു.

- **സാൻഡ്ബോക്സ്.** മോഡൽ എഴുതുന്ന കോഡ് ഓപ്പറേറ്റിംഗ് സിസ്റ്റത്തിന്റെ സാൻഡ്ബോക്സിൽ പ്രവർത്തിക്കുന്നു:
  - macOS-ൽ സീറ്റ്‌ബെൽറ്റ്, Windows-ൽ AppContainer, Linux-ൽ seccomp (bubblewrap) ഉപയോഗിച്ച് Landlock (കോഡ് അനുവദിച്ച സൈറ്റുകൾക്ക് എത്താൻ ശ്രമിക്കുമ്പോൾ, അല്ലെങ്കിൽ kernel 5.13-ൽ പഴയതാണെങ്കിൽ);
  - ഇത് അതിന്റെ ലാബിലേക്ക് മാത്രം എഴുതാൻ കഴിയും;
  - ഇത് `~/.ssh`, ക്ലൗഡ് ലോഗിനുകൾ, ബ്രൗസർ പ്രൊഫൈലുകൾ അല്ലെങ്കിൽ `keys.env` വായിക്കാൻ കഴിയില്ല;
  - ഇതിന്റെ പരിസ്ഥിതിയിൽ കീ, ടോക്കൺ അല്ലെങ്കിൽ പാസ്‌വേഡ് ഒന്നും ഇല്ല.
- **നെറ്റ്‌വർക്ക്.** `hosts` സജ്ജീകരണത്തിൽ സൈറ്റുകൾ പട്ടികപ്പെടുത്താത്ത പക്ഷം ഓഫ് ആണ്.
- **API കീകൾ.** നിങ്ങൾ ഒരു സൈറ്റിനായി അനുവദിക്കുന്ന കീ ആ സൈറ്റിലേക്കുള്ള വഴിയിൽ മാത്രം മാറ്റിസ്ഥാപിക്കപ്പെടുന്നു, കൂടാതെ വായിക്കുന്ന അഭ്യർത്ഥനകളിൽ മാത്രം. കോഡ് ഒരു സ്റ്റാൻഡ്-ഇൻ കാണുന്നു.
- **അംഗീകാരങ്ങൾ.** ഫയലുകൾ ഡിലീറ്റ് ചെയ്യുക, ക്രെഡൻഷ്യലുകൾ വായിക്കുക, പുതിയ അല്ലെങ്കിൽ കുറച്ച് ഉപയോഗിക്കുന്ന പാക്കേജ് ഇൻസ്റ്റാൾ ചെയ്യുക, അല്ലെങ്കിൽ മറ്റൊരു MCP സെർവറിന്റെ ഉപകരണങ്ങൾ ഉപയോഗിക്കുക തുടങ്ങിയ ഘട്ടങ്ങൾ നിങ്ങളുടെ സമ്മതം വരെ കാത്തിരിക്കും. നിലവിലില്ലാത്ത ഒരു പാക്കേജ് നിരാകരിക്കപ്പെടും.
- **പുറത്തുനിന്നുള്ള ടെക്സ്റ്റ്.** ഫയലുകൾ, പേജുകൾ, ഉപകരണ ഔട്ട്പുട്ടുകൾ മറഞ്ഞിരിക്കുന്ന അക്ഷരങ്ങളിൽ നിന്ന് ശുദ്ധീകരിക്കപ്പെടുകയും ഇൻജെക്റ്റഡ് കമാൻഡുകൾക്കായി പരിശോധിക്കപ്പെടുകയും ചെയ്യുന്നു. കണ്ടെത്തിയ ഏതെങ്കിലും വസ്തു നിങ്ങൾക്ക് കാണിക്കുകയും മോഡലിനായി അടയാളപ്പെടുത്തുകയും ചെയ്യും.
- **റെക്കോർഡ്.** ഓരോ ലാബിന്റെ `decisions.jsonl` അനുവദിച്ചതും നിരാകരിച്ചതും രേഖപ്പെടുത്തുന്നു.
- **നിങ്ങളുടെ സജ്ജീകരണം പരിശോധിക്കൽ.** `pacwiz audit` ഒരു തുറവുണ്ടാക്കുന്ന ഏതെങ്കിലും സജ്ജീകരണവും, ഇതുവരെ പ്രതിരോധങ്ങൾ തടഞ്ഞതും പട്ടികപ്പെടുത്തുന്നു.

[THREATS.md](../../THREATS.md) AI ഉപകരണം ഹാനി ചെയ്യാൻ അറിയപ്പെടുന്ന ഓരോ മാർഗവും pacwiz അതിനെക്കുറിച്ച് എന്ത് ചെയ്യുന്നു എന്ന് വിശദീകരിക്കുന്നു. [SECURITY.md](../../SECURITY.md) പ്രശ്നം റിപ്പോർട്ട് ചെയ്യാനുള്ള മാർഗം പറയുന്നു.

## ക്രമീകരണങ്ങൾ

`pacwiz config` ഓരോ ക്രമീകരണവും അതിന്റെ പരിസ്ഥിതി വ്യത്യാസവും ഡീഫോൾട്ടും പട്ടികപ്പെടുത്തുന്നു. `pacwiz config set KEY VALUE` ഒരു ക്രമീകരണം സംരക്ഷിക്കുന്നു.

| ക്രമീകരണം | ഇത് എന്താണ് ചെയ്യുന്നത് |
|---|---|
| `model` | ഏത് മോഡൽ ഉപയോഗിക്കണം |
| `approvals` | `ask` (ഓരോ ഘട്ടവും), `auto` (മാത്രം അപകടകരമായ ഘട്ടങ്ങൾ), `off` |
| `hosts` | മോഡൽ കോഡ് എത്താൻ കഴിയുന്ന സൈറ്റുകൾ, ഉദാഹരണത്തിന് `pypi.org,cran.r-project.org` |
| `keyhosts` | ഏത് കീ ഏത് സൈറ്റിലേക്ക് പോകാം (`NAME=host`; `NAME:write=host` അതിനെ എഴുതാൻ അനുവദിക്കുന്നു) |
| `ctx` | മോഡലിന്റെ കോൺടെക്സ്റ്റ് വിൻഡോ, ടോക്കണുകളിൽ |
| `steps` | ഒരു ചോദ്യത്തിന് എടുക്കാവുന്ന പരമാവധി ചുറ്റുകൾ (ഡീഫോൾട്ടായി 25) |
| `max_tokens` | ഓരോ ചോദ്യത്തിനുമുള്ള ടോക്കൺ പരിധി; ഡീഫോൾട്ടായി ഓഫാണ് |

കീസുകൾ pacwiz ന്റെ ഫോൾഡറിലുള്ള `keys.env` ലാണ് നിലനിൽക്കുന്നത്, നിങ്ങൾക്ക് മാത്രം വായിക്കാൻ സാധിക്കും.

## ബെഞ്ച്മാർക്കുകളും പരീക്ഷണങ്ങളും

- [BENCH.md](../../BENCH.md): വേഗത, വലുപ്പം, ഇൻസ്റ്റാൾ സമയം എന്നിവ, `bench/` ലെ സ്ക്രിപ്റ്റുകൾ ഉപയോഗിച്ച് അളക്കപ്പെടുന്നു, ഓരോ പുഷ്‌ക്കും പ്രധാന ശാഖയിൽ അപ്ഡേറ്റ് ചെയ്യപ്പെടുന്നു.
- [bench/accuracy](../../bench/accuracy): pacwiz, Claude Code, Codex, Hermes എന്നിവ ഒരേ മോഡലിൽ ഒരേ ചോദ്യങ്ങൾക്ക് ഉത്തരം നൽകുന്നു.
- [bench/redteam](../../bench/redteam): ഡാറ്റാ ഫയലിൽ മറഞ്ഞിരിക്കുന്ന പന്ത്രണ്ട് ഇൻജെക്ഷൻ ആക്രമണങ്ങൾ, യഥാർത്ഥ മോഡലിലൂടെ പ്രവർത്തിക്കുന്നു.
- `core/tests/breach.sh` ഓരോ പുഷിലും, Linux, macOS, Windows എന്നിവയിൽ പ്രവർത്തിക്കുന്നു. മോഡൽ വഞ്ചിക്കപ്പെട്ടാൽ ഏത് കോഡ് എത്താൻ കഴിയും എന്ന് ഇത് പരിശോധിക്കുന്നു: ഫയലുകൾ, ക്രെഡൻഷ്യലുകൾ, കീകൾ, നെറ്റ്‌വർക്കുകൾ.

## റിപ്പോസിറ്ററി

| ഫോൾഡർ | ഉള്ളടക്കം |
|---|---|
| `core/` | pacwiz പ്രോഗ്രാം (Rust) |
| `r/`, `clients/` | R ക്ലയന്റ് കൂടാതെ മറ്റ് ഭാഷകളുടെ ക്ലയന്റുകൾ |
| `bench/` | ബെഞ്ച്മാർക്കുകൾ |
| `.github/workflows/` | CI: Linux, macOS, Windows (x86, ARM), FreeBSD, OpenBSD, NetBSD, ഒമ്പത് Linux വിതരണങ്ങൾ (Wolfi ഉൾപ്പെടെ), fuzzing, CodeQL, sanitizers |

ഡോക്യുമെന്റേഷൻ: https://pacwiz.crimlab.dev

## Citing pacwiz

GitHub-ന്റെ “Cite this repository” ബട്ടൺ ഉപയോഗിക്കുക, അത് [CITATION.cff](../../CITATION.cff) വായിക്കുന്നു. ഇത് pacwiz‑ന്റെ സൈറ്റേഷൻ നൽകുന്നു, കൂടാതെ അവരുടെ ഫലങ്ങൾ നിങ്ങൾ ഉപയോഗിച്ചാൽ അതിന്റെ റഫറൻസുകളിൽ ബെഞ്ച്മാർക്കുകൾ പട്ടികപ്പെടുത്തുന്നു.

## ലൈസൻസ്

- **സോഫ്റ്റ്വെയർ** (c) 2026 Vansh Singh Ruhela (rootcoder007) എന്നവരുടെ കോപിറൈറ്റ് ആണ്, കൂടാതെ നിങ്ങളുടെ തിരഞ്ഞെടുപ്പിൽ (SPDX: `Apache-2.0 OR BSD-3-Clause OR MIT`) [Apache License 2.0](../../LICENSE-APACHE), the [BSD 3-Clause License](../../LICENSE-BSD) or the [MIT License](../../LICENSE-MIT)] എന്നിവയിൽ ഏതെങ്കിലും ഒരു ലൈസൻസിൽ ലൈസൻസ് ചെയ്തിരിക്കുന്നു. സംഭാവനകൾ മൂന്നു ലൈസൻസുകളിലും സ്വീകരിക്കുന്നു.
- **ബെഞ്ച്മാർക്ക് ഫലങ്ങളും ഡാറ്റയും** (`BENCH.md` and the questions, data and results in `bench/accuracy/` and `bench/redteam/`) [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/) പ്രകാരം ലൈസൻസ് ചെയ്തിരിക്കുന്നു. നിങ്ങൾക്ക് അവ വീണ്ടും ഉപയോഗിക്കാൻ കഴിയും, നിങ്ങൾ "pacwiz benchmarks, © 2026 Vansh Singh Ruhela (rootcoder007)" എന്ന് ക്രെഡിറ്റ് നൽകുകയും അവയിൽ നിന്ന് നിങ്ങൾ നിർമ്മിക്കുന്നതിനെ സമാനമായി പങ്കിടുകയും ചെയ്താൽ. കാണുക [bench/LICENSE.md](../../bench/LICENSE.md); `REUSE.toml` ഫയലുകൾ കൃത്യമായി പട്ടികപ്പെടുത്തുന്നു.
