#!/bin/sh
# winget-pkgs manifests for a release: sh make.sh VERSION SHA256_X64 SHA256_ARM64 OUTDIR
# The submission is a pull request to microsoft/winget-pkgs, sent by hand.
set -eu
v=$1 x=$2 a=$3 o=$4/r/rootcoder007/pacwiz/$1
u=https://github.com/rootcoder007/pacwiz/releases/download/v$v
mkdir -p "$o"
cat > "$o/rootcoder007.pacwiz.yaml" <<M
PackageIdentifier: rootcoder007.pacwiz
PackageVersion: $v
DefaultLocale: en-US
ManifestType: version
ManifestVersion: 1.6.0
M
cat > "$o/rootcoder007.pacwiz.locale.en-US.yaml" <<M
PackageIdentifier: rootcoder007.pacwiz
PackageVersion: $v
PackageLocale: en-US
Publisher: Vansh Singh Ruhela
PackageName: pacwiz
PackageUrl: https://pacwiz.crimlab.dev
License: Apache-2.0 OR BSD-3-Clause OR MIT
LicenseUrl: https://github.com/rootcoder007/pacwiz/blob/v$v/LICENSE
ShortDescription: AI package manager and research agent
Tags: [package-manager, agent, r, python, sandbox]
ManifestType: defaultLocale
ManifestVersion: 1.6.0
M
cat > "$o/rootcoder007.pacwiz.installer.yaml" <<M
PackageIdentifier: rootcoder007.pacwiz
PackageVersion: $v
InstallerType: portable
Commands: [pacwiz]
Installers:
  - Architecture: x64
    InstallerUrl: $u/pacwiz-windows-x86_64.exe
    InstallerSha256: $x
  - Architecture: arm64
    InstallerUrl: $u/pacwiz-windows-aarch64.exe
    InstallerSha256: $a
ManifestType: installer
ManifestVersion: 1.6.0
M
ls "$o"
