# Install pacwiz on Windows (no administrator rights):
#   irm https://pacwiz.crimlab.dev/install.ps1 | iex
# Downloads the release, checks its SHA-256, puts it in %LOCALAPPDATA%\pacwiz\bin and adds that to PATH.
$ErrorActionPreference = 'Stop'
$repo = 'rootcoder007/pacwiz'
$version = if ($env:PACWIZ_VERSION) { $env:PACWIZ_VERSION } else { 'latest' }
if (-not [Environment]::Is64BitOperatingSystem) { throw 'pacwiz needs 64-bit Windows' }
# ARM64 Windows: the native build (an x64 PowerShell there may report AMD64, so the CPU name counts)
$arch = if ($env:PROCESSOR_ARCHITECTURE -eq 'ARM64' -or $env:PROCESSOR_IDENTIFIER -match 'ARM') { 'aarch64' } else { 'x86_64' }
$asset = "pacwiz-windows-$arch.exe"
$url = switch ($version) {
  'latest' { "https://github.com/$repo/releases/latest/download/$asset" }
  'dev' { "https://github.com/$repo/releases/download/dev/$asset" }
  default { "https://github.com/$repo/releases/download/v$($version.TrimStart('v'))/$asset" }
}
if ($version -eq 'latest') {
  # no real release yet (a 404): the newest build of main (the dev pre-release). Any other
  # failure is an error: a network fault must not swap the release for dev.
  try { Invoke-WebRequest -UseBasicParsing -Method Head -Uri $url | Out-Null }
  catch {
    $r = $_.Exception.Response
    if (-not $r -or [int]$r.StatusCode -ne 404) { throw "could not reach $url`: $($_.Exception.Message)" }
    # the 404 cannot tell no release from a release without this platform: GitHub's API can
    $api = 0
    try { $api = [int](Invoke-WebRequest -UseBasicParsing -Method Head -Uri "https://api.github.com/repos/$repo/releases/latest").StatusCode }
    catch { if ($_.Exception.Response) { $api = [int]$_.Exception.Response.StatusCode } }
    if ($api -ge 200 -and $api -lt 300) { throw "the latest release has no $asset; set PACWIZ_VERSION=dev for the newest build of main" }
    if ($api -ne 404) { throw "could not ask GitHub whether there is a release (HTTP $api)" }
    $url = "https://github.com/$repo/releases/download/dev/$asset"
    Write-Host 'Note: no release yet, so this installs the newest build of main (the dev pre-release).' -ForegroundColor Yellow
  }
}
$dir = Join-Path $env:LOCALAPPDATA 'pacwiz\bin'
New-Item -ItemType Directory -Force -Path $dir | Out-Null
$tmp = Join-Path ([IO.Path]::GetTempPath()) ("pacwiz-" + [guid]::NewGuid())
Write-Host "Downloading $asset ..."
# the dev build's files are replaced on every push, each missing for a few seconds while it is
# swapped: look again for up to 30 seconds before giving up on it
for ($n = 0; $n -lt 3; $n++) {
  try { Invoke-WebRequest -UseBasicParsing -Method Head -Uri $url | Out-Null; break } catch { Start-Sleep -Seconds 10 }
}
try {
  Invoke-WebRequest -UseBasicParsing -Uri $url -OutFile $tmp
  # to a file, then read as text: GitHub serves .sha256 as binary, and .Content would be bytes
  Invoke-WebRequest -UseBasicParsing -Uri "$url.sha256" -OutFile "$tmp.sha256"
  $want = ((Get-Content -Raw "$tmp.sha256").Trim() -split '\s+')[0]
  Remove-Item "$tmp.sha256"
} catch {
  throw "no release for $asset yet. Build from source: git clone https://github.com/$repo; cargo build --release --manifest-path pacwiz/core/Cargo.toml"
}
$got = (Get-FileHash -Algorithm SHA256 $tmp).Hash
if ($got.ToLower() -ne $want.ToLower()) {
  # the dev build is replaced on every push: the file and its checksum can come from two builds
  # if one lands in between, so both are fetched once more before refusing
  Invoke-WebRequest -UseBasicParsing -Uri $url -OutFile $tmp
  Invoke-WebRequest -UseBasicParsing -Uri "$url.sha256" -OutFile "$tmp.sha256"
  $want = ((Get-Content -Raw "$tmp.sha256").Trim() -split '\s+')[0]
  Remove-Item "$tmp.sha256"
  $got = (Get-FileHash -Algorithm SHA256 $tmp).Hash
  if ($got.ToLower() -ne $want.ToLower()) { Remove-Item $tmp; throw 'checksum mismatch: refusing to install' }
}
# The signature, when cosign is here (or required with PACWIZ_REQUIRE_SIGNATURE=1): Sigstore's
# record that the file was built by this repository's own workflow. The checksum alone comes from
# the same place as the file, so it shows the download is whole, not who made it.
$check = 'sha256 ok'
if (Get-Command cosign -ErrorAction SilentlyContinue) {
  $issuer = 'https://token.actions.githubusercontent.com'
  # dots escaped: each would match any character in a regular expression
  $wf = "^https://github\.com/$([regex]::Escape($repo))/\.github/workflows"
  if ($url -like '*/releases/download/dev/*') {
    Invoke-WebRequest -UseBasicParsing -Uri "$url.sigstore.json" -OutFile "$tmp.bundle"
    & cosign verify-blob --bundle "$tmp.bundle" --certificate-oidc-issuer $issuer --certificate-identity-regexp "$wf/dev\.yml@refs/heads/main$" $tmp *> $null
    $ok = $LASTEXITCODE -eq 0
    Remove-Item "$tmp.bundle"
  } else {
    # a release signs its SHA256SUMS; the file must be in it
    $base = $url.Substring(0, $url.LastIndexOf('/'))
    Invoke-WebRequest -UseBasicParsing -Uri "$base/SHA256SUMS" -OutFile "$tmp.sums"
    Invoke-WebRequest -UseBasicParsing -Uri "$base/SHA256SUMS.sigstore.json" -OutFile "$tmp.bundle"
    & cosign verify-blob --bundle "$tmp.bundle" --certificate-oidc-issuer $issuer --certificate-identity-regexp "$wf/release\.yml@refs/tags/v[0-9]+\.[0-9]+\.[0-9]+$" "$tmp.sums" *> $null
    $listed = Get-Content "$tmp.sums" | Where-Object { ($_ -split '\s+')[0] -eq $got.ToLower() -and ($_ -split '\s+')[-1].TrimStart('*') -eq $asset }
    $ok = ($LASTEXITCODE -eq 0) -and $listed
    Remove-Item "$tmp.sums", "$tmp.bundle"
  }
  if (-not $ok) { Remove-Item $tmp; throw 'the signature does not match: refusing to install' }
  $check = 'sha256 + signature ok'
} elseif ($env:PACWIZ_REQUIRE_SIGNATURE) {
  Remove-Item $tmp
  throw 'cosign is needed to check the signature (PACWIZ_REQUIRE_SIGNATURE is set): https://docs.sigstore.dev/cosign/system_config/installation/'
}
Write-Host "$asset`: $check"
Move-Item -Force $tmp (Join-Path $dir 'pacwiz.exe')
Write-Host "Installed $dir\pacwiz.exe"
$user = [Environment]::GetEnvironmentVariable('Path', 'User')
if (-not ($user -split ';' | Where-Object { $_ -eq $dir })) {
  [Environment]::SetEnvironmentVariable('Path', "$user;$dir", 'User')
  Write-Host "Added $dir to your PATH"
}
Write-Host ''
# the pacwiz mark (Hermes Trismegistus raising a neural network), engraved a row at a time; the red
# path is between { and }. Colour only where the console understands it.
$plate = @'



        ⢀⡠⠴⠒⡲⠓⢺⠒⠦⢤⡀
      ⢀⠔⠉  ⢠⣣⣶⣦⣃  ⠈⠓⣄
     ⣰⠫⣿⣿⡒⡉⡹⡼⠋⢳⢽⠁⡓⣾⣿⡎⢧
    ⢠⢇⣀⠬⠼⡶⡝⣟⣳⣾⣶⢻⣛⢶⠯⠬⣀⡈⣇
    ⢸⠁⠠{⣾⣷⣝⣞}⡧⡎⠉⢙⢼⣹{⣚⣵⣿⡆}⠈⣳                        ⢤⠢
    ⠸⡝⠢⠭⢍⣮{⣏⣟⣻⣿⣿⣺⣙⣽}⡥⠭⠔⠊⡗                   ⢀⡤⣚⠙⢂⡅⠮
     ⢳⡠⣾⣾⡕⡊⢫⢧⡁⣰⢽⠉⡒⣽⣾⡆⡸⠁                  ⠴⡳⠌⣣⢺⡝⡇
      ⠱⢍⠁ ⠉⢙⡺⣿⡟⡞⠉ ⠈⣉⠞⠁                 ⢀⢺⠴⡁⠄⣻⢽⡃⡊⠈
       ⠈⠙⠢⢤⣀⣣⣀⣰⣁⢤⠴⠚⠁                 ⢀⡄⢋⡇⢱⠡⠊⡗⢟⠠⡂
        ⠐⠑⠧⡙⡍⡯⠋⠙⠂⠃⠁                  ⡢⣯⠠⠋⢁⣔⣻⡑⠲⢄
             ⡀                      ⢇⢏⡗⢀⡾⣱⢈⠚⡌⠂⠈⢳⡀
          ⢠⣄⢄⡃                     ⣘⣊⢿⣤⡼⣹⢣⠅⡆⡀⠡⡀⠈⢇
          ⣯⠖⠆⠜⠂⠄⠔                 ⢀⠻⣿⣿⣾⣾⣾⡀⠈⠂⢡⠂⡀ ⠰
         ⣚⣧⠞⠁⢈⡁ ⠄                 ⡀⣁⢽⠃ ⠄⢀⣇⢔⢆ ⠠ ⠄⢨
         ⣿⣇⡏⠉⡪⠅                   ⡿⣵⡿⣣⣳⣾⣲⡅⢩⢔⠂   ⢰
        ⢈⡿⢣⠂⢸⡏⠂                ⢀⢴⢶⡶⡦⣅⣄⠙⠻⠋⢨⢸⠑⣀⠠⠰ ⢐
        ⢰⠙⠂⡀⡘⡀                 ⠐⡆⣵⣯⣵⣎⢿⠡⣴⠂⢻⡀ ⢵⢀⡀  ⠇
       ⢀⡠⣗⡯⠟⠃⠁                  ⠘⣦⡽⡫⠻⠋⠂⠁ ⠈⠳⠂ ⢁   ⠣
    ⢀⣤⠞⠁⣧⠋ ⠂⣄⠤              ⡀⡀⡀⠄⢄⠎⣬ ⣂⣂⢀ ⣄⣶⣿⠄⠂ ⢹⠠⢀⠠⠁
  ⠐⠻⠋  ⢊⣁⣀⡦ ⠄⠰           ⣤⣂⡵⢝⢄⠠⠄⠎⢧⠩⡠⢹⣿⣿⣪⣿⣿⡻⡅⢀⢄⢪⠪⡂⡢⠄⣀⡀
       ⢌⢐⣿⡽⣞⠠         ⠴⣔⢠⢤⢤⠰⡯⡳⢱⡰⢒⣚⣇⢹⠦⢭⡻⡿⣛⠝⡏⣢⠮⡣⡧⠕⣕⢓⠦⠃ ⢀
       ⠅⢸⢺⡿⣏⠆  ⣀ ⢀⢠⠲⣡⡺⢁⠙⢷⡹⡧⣵⡤⣆⠷⡘⡝⣽⣸⡨⡷⠷⢨⢁⡭⢄⠁⢠⡘⠳⠓⢨⠇⢱⠃
        ⠇⣿⣟⣼⠁⠠⠁⠈⡢⢈⡢⠜⠺⠂⡋⢏⡮⢻⡜⣷⢬⣫⡦⣲⢸⢩⣥⢇ ⠚⢡⢸⢠⢱⠠⠐⠉  ⢸⠉⢜    ⢁⠂ ⠂
       ⢸⢨⠗⢕⣿⡂⡜   ⣈ ⢻⢔⣫⣾⢏⣡⢤⡻⡄⠁⣝⣾⢗⠅⡇⠵⢝ ⣱ ⠈⣲⠃⡂⢅  ⡀⢝⠈⡆⠠ ⠂ ⢀    ⢀
       ⠨⣷⠅⢼⢽⢗⡂   ⣀⡈ ⠟⣼⠟⢋⣥⢫⡷⠹⣄⢳⣋⢳⢃⠜⠾⢞⡄⢸⢑⠄⡌⡁⡎⢸   ⢼ ⡇⠸ ⡐⢀ ⢁⠠ ⠄⡃
        ⢿⡄⢪⡏⡗⢀  ⠠⢹⡀⠈⠃⠰⣇⢟⢡⣿⣃⣴⣜⢧⢻⡨⡮⡊⡓⠃⡇⢘⢊⠐⠌⡄⡣⠰ ⠁ ⢸⠄⡃⢘ ⠨  ⠠⠂ ⠈⠰
        ⡪⡧⡘⢥⠂⡂⠒   ⡨⠂  ⠘⠣⠞⢏⣱⣎⣿⠈⠳⣜⠁⠮⢸⠁⢇⢈⠤⡄⡅⠂⢸⣜⡀  ⢘⠄⡣ ⠅⠘⡀ ⢐  ⠈⠂
        ⢸⡜⠃⡊⠄    ⢁⠇⡂ ⢀⢘⠃⠫⣚⠋⣼⣧⡶⢳⢯⠛⢵⡸ ⡗ ⢥⢀⢪⡂⠈⢮⡢  ⠈⠆⡊ ⡂⠐⡄  ⠁  ⠁
        ⢨⡇⢀⠈  ⠂⠁ ⣀⠄⠁ ⣶⡱⡼⣃⠈⡣⢟⠉⣰⠇⣿⢁⡴⢜⣧⠇⠰⡵⡰⠄⣏⠆⢹⢔⠐⡀ ⢽⠁ ⡅⠐⡠  ⡄⠐ ⠁
        ⠐⣿⡀⠨⠂⠐⠔⡔⣁⠸⠱⡀⢢⢈⠐⣣⣵⠏⠁⢈⡙⣋⡐⣿⡾⢋⡇⠷⠂⢸⠁⡃⢫⠨⡇⠨⡊⢇⠂ ⣛⡀ ⡂⡸⣘  ⠅
         ⢀⡷ ⢘⢠⣷⣇⠩⠤⡃⠁⣵⠃⠆⣻⡟  ⢐⣮⠈⣑⢫⡴⢼⢁⢛⠃⡈⢔⠔⢨⡊⣇ ⢱⢪⠐ ⢨⡅ ⠰⢕⡲  ⡁ ⢀
         ⢾⣿⣆⡀⢄⡻⡇⠐⠹ ⣸⣿  ⣽  ⢐⢸⠏⢄⡉ ⠨⠉⠓⠎⠡⢨⣝⣁⣆⠨⡈⣇⠄⠭⠆⠄ ⠄ ⣑⢎⢜  ⠄  ⣰
         ⢽⣿⣿⡅⠈⢿⡡⠪⢀⠦⢹⣽⡦ ⣁⠠ ⢐⠨⠠  ⠑⣑⠄⡀ ⢀ ⠐    ⠂ ⠙ ⠈   ⢰⠱⡑⡀ ⠅  ⣺
         ⢺⣿⡏⠱⠘⠙⣗⠽⡆⣄⡌⠻⢳⠨⡂⠠ ⢢⠅⡢⢀⠑⢔⢎⡣⡘⡂⠕⠠⢠⢆⠇⠢⡀  ⠂     ⢘⢎⢍  ⡂⠈ ⠦
          ⠛⢁⢀⡺⣠⡡⠐⣳⡛⠁⠐⠐⠊⠄⢀ ⢐⣕⠄⢰⡔⢱⢱⢣⡹⡀⢀⠘⠎⡔⠁⢁ ⠩⢀⠈     ⠨⢌⢔     ⠁
         ⠰⡀⠩⠈⡂⢳⢀⡀⡀⢸⣶ ⢈ ⠁ ⡄⠈⢶⣷⡨⣁⠴ ⢣⠁⠡ ⠡⠥⠃⠂ ⢈       ⡰ ⢁⢡ ⠐
         ⠈⠸⡐ ⢚⠭⠃⠂⠂ ⣇ ⠁⢔⡆⢢⠸⣄⣕⣿⣷⡈⢷⡄ ⠁ ⠁⢀ ⠂⠁   ⠂ ⠄⠴⢊⢄  ⡃⠅ ⠐   ⠸
         ⠈   ⠐⣢⠡⠐⡀⢐⣿⡟ ⢑⠈⠸⣇⡹⣿⠺⣿⣷ ⢻⣆⡘⠶⣶⣐⡞⠟⢷⣦⡄ ⠦⣔⠶⣦⡶⠖⠊⠁⠊⠔ ⢲  ⡀
'@
$vt = $Host.UI.SupportsVirtualTerminal -and -not $env:NO_COLOR
$e = [char]27
foreach ($row in ($plate -split "`n")) {
  $row = $row.TrimEnd("`r")
  if ($vt) { $row = "$e[38;2;232;214;170m" + $row.Replace('{', "$e[38;2;224;83;58m").Replace('}', "$e[38;2;232;214;170m") + "$e[0m" }
  else { $row = $row.Replace('{', '').Replace('}', '') }
  Write-Host "  $row"
  Start-Sleep -Milliseconds 25
}
& (Join-Path $dir 'pacwiz.exe') banner words
# a first install in a real console goes straight into setup; scripts and CI do not
if (-not $env:CI -and -not $env:PACWIZ_NO_SETUP -and [Environment]::UserInteractive -and -not [Console]::IsInputRedirected) {
  & (Join-Path $dir 'pacwiz.exe') setup --if-new
}
Write-Host "`nNext: pacwiz to ask; pacwiz setup picks or changes the model any time."
Write-Host "Open a new terminal first, so pacwiz is on your PATH."
