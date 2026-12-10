# Built offline from the release's vendored source (the crates it needs inside), as COPR and
# the openSUSE Build Service build without network.
Name:           pacwiz
Version:        0.1.0
Release:        1%{?dist}
Summary:        AI package manager and research agent
License:        Apache-2.0 OR BSD-3-Clause OR MIT
URL:            https://pacwiz.crimlab.dev
Source0:        https://github.com/rootcoder007/pacwiz/releases/download/v%{version}/pacwiz-%{version}-vendored.tar.gz
BuildRequires:  cargo >= 1.89
BuildRequires:  rust >= 1.89
BuildRequires:  gcc

%description
pacwiz installs and updates packages for R, Python, Node, Rust, Go, Ruby and Java, keeps track
of the copies of your git repositories, and, with a language model, answers research questions
by running code in a sandbox, keeping every step to replay.

%prep
%autosetup -n pacwiz-%{version}

%build
cd core
cargo build --release --frozen --offline

%check
cd core
cargo test --release --frozen --offline --lib

%install
install -Dm755 core/target/release/pacwiz %{buildroot}%{_bindir}/pacwiz

%files
%license LICENSE-APACHE LICENSE-BSD LICENSE-MIT
%doc README.md NEWS.md
%{_bindir}/pacwiz

%changelog
* Wed Dec 09 2026 Vansh Singh Ruhela <vsruhela@proton.me> - 0.1.0-1
- First release
