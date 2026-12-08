# Install pacwiz on Windows (no administrator rights):
#   irm https://pacwiz.crimlab.dev/install.ps1 | iex
# Downloads the release, checks its SHA-256, puts it in %LOCALAPPDATA%\pacwiz\bin and adds that to PATH.
$ErrorActionPreference = 'Stop'
$repo = 'rootcoder007/pacwiz'
$version = if ($env:PACWIZ_VERSION) { $env:PACWIZ_VERSION } else { 'latest' }
$arch = if ([Environment]::Is64BitOperatingSystem) { 'x86_64' } else { throw 'pacwiz needs 64-bit Windows' }
$asset = "pacwiz-windows-$arch.exe"
$url = switch ($version) {
  'latest' { "https://github.com/$repo/releases/latest/download/$asset" }
  'dev' { "https://github.com/$repo/releases/download/dev/$asset" }
  default { "https://github.com/$repo/releases/download/v$($version.TrimStart('v'))/$asset" }
}
if ($version -eq 'latest') {
  # no real release yet: the newest build of main (the dev pre-release)
  try { Invoke-WebRequest -UseBasicParsing -Method Head -Uri $url | Out-Null } catch { $url = "https://github.com/$repo/releases/download/dev/$asset" }
}
$dir = Join-Path $env:LOCALAPPDATA 'pacwiz\bin'
New-Item -ItemType Directory -Force -Path $dir | Out-Null
$tmp = Join-Path ([IO.Path]::GetTempPath()) ("pacwiz-" + [guid]::NewGuid())
Write-Host "Downloading $asset ..."
try {
  Invoke-WebRequest -UseBasicParsing -Uri $url -OutFile $tmp
  $want = ((Invoke-WebRequest -UseBasicParsing -Uri "$url.sha256").Content -split '\s+')[0]
} catch {
  throw "no release for $asset yet. Build from source: git clone https://github.com/$repo; cargo build --release --manifest-path pacwiz/core/Cargo.toml"
}
$got = (Get-FileHash -Algorithm SHA256 $tmp).Hash
if ($got.ToLower() -ne $want.ToLower()) { Remove-Item $tmp; throw 'checksum mismatch: refusing to install' }
Move-Item -Force $tmp (Join-Path $dir 'pacwiz.exe')
Write-Host "Installed $dir\pacwiz.exe"
$user = [Environment]::GetEnvironmentVariable('Path', 'User')
if (-not ($user -split ';' | Where-Object { $_ -eq $dir })) {
  [Environment]::SetEnvironmentVariable('Path', "$user;$dir", 'User')
  Write-Host "Added $dir to your PATH"
}
Write-Host ''
& (Join-Path $dir 'pacwiz.exe') banner
Write-Host "`nInstalled. Open a new terminal, then run:`n  pacwiz"
