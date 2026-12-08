# Install jarviz on Windows (no administrator rights):
#   irm https://raw.githubusercontent.com/rootcoder007/jarviz/main/install.ps1 | iex
# Downloads the release, checks its SHA-256, puts it in %LOCALAPPDATA%\jarviz\bin and adds that to PATH.
$ErrorActionPreference = 'Stop'
$repo = 'rootcoder007/jarviz'
$version = if ($env:JARVIZ_VERSION) { $env:JARVIZ_VERSION } else { 'latest' }
$arch = if ([Environment]::Is64BitOperatingSystem) { 'x86_64' } else { throw 'jarviz needs 64-bit Windows' }
$asset = "jarviz-windows-$arch.exe"
$url = if ($version -eq 'latest') { "https://github.com/$repo/releases/latest/download/$asset" } else { "https://github.com/$repo/releases/download/v$($version.TrimStart('v'))/$asset" }
$dir = Join-Path $env:LOCALAPPDATA 'jarviz\bin'
New-Item -ItemType Directory -Force -Path $dir | Out-Null
$tmp = Join-Path ([IO.Path]::GetTempPath()) ("jarviz-" + [guid]::NewGuid())
Write-Host "Downloading $asset ..."
try {
  Invoke-WebRequest -UseBasicParsing -Uri $url -OutFile $tmp
  $want = ((Invoke-WebRequest -UseBasicParsing -Uri "$url.sha256").Content -split '\s+')[0]
} catch {
  throw "no release for $asset yet. Build from source: git clone https://github.com/$repo; cargo build --release --manifest-path jarviz/core/Cargo.toml"
}
$got = (Get-FileHash -Algorithm SHA256 $tmp).Hash
if ($got.ToLower() -ne $want.ToLower()) { Remove-Item $tmp; throw 'checksum mismatch: refusing to install' }
Move-Item -Force $tmp (Join-Path $dir 'jarviz.exe')
Write-Host "Installed $dir\jarviz.exe"
$user = [Environment]::GetEnvironmentVariable('Path', 'User')
if (-not ($user -split ';' | Where-Object { $_ -eq $dir })) {
  [Environment]::SetEnvironmentVariable('Path', "$user;$dir", 'User')
  Write-Host "Added $dir to your PATH"
}
Write-Host ''
& (Join-Path $dir 'jarviz.exe') banner
Write-Host "`nInstalled. Open a new terminal, then run:`n  jarviz"
