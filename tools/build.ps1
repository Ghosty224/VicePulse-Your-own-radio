param([switch]$Install)
$ErrorActionPreference = "Stop"

$root = Split-Path $PSScriptRoot
$mods = "$env:LOCALAPPDATA\CNF-Larp-Community\mods"
$out = "$root\target\publish"
$package = "$out\vicepulse"
$saved = $env:CARGO_ENCODED_RUSTFLAGS

$flags = @(
    "--remap-path-prefix=$env:USERPROFILE=home",
    "--remap-path-prefix=$root=vicepulse",
    "-Clink-arg=/PDBALTPATH:%_PDB%"
)
$env:CARGO_ENCODED_RUSTFLAGS = $flags -join [char]0x1f
cargo build --release --locked --manifest-path "$root\Cargo.toml" --target-dir $out
$built = $LASTEXITCODE -eq 0
$env:CARGO_ENCODED_RUSTFLAGS = $saved
if (-not $built) {
    Write-Host "Build failed."
    exit 1
}

$dll = "$out\release\vicepulse.dll"
$bytes = [IO.File]::ReadAllBytes($dll)
$name = Split-Path $env:USERPROFILE -Leaf
$private = "\Users\$name", "/Users/$name", "/home/$name"
$texts = [Text.Encoding]::ASCII.GetString($bytes), [Text.Encoding]::Unicode.GetString($bytes)
if ($texts | Where-Object { $text = $_; $private | Where-Object { $text.IndexOf($_, [StringComparison]::OrdinalIgnoreCase) -ge 0 } }) {
    Write-Host "The plugin contains a path with your Windows user name: not packaged."
    exit 1
}

$version = (Select-String -Path "$root\Cargo.toml" -Pattern '^version = "(.+)"').Matches[0].Groups[1].Value
$zip = "$out\vicepulse-$version.zip"
New-Item -ItemType Directory -Force $package | Out-Null
Copy-Item $dll "$package\vicepulse.asi" -Force
Copy-Item -LiteralPath "$root\VicePulse-Commercials" -Destination $package -Recurse -Force
Copy-Item -LiteralPath "$root\LICENSE" -Destination $package -Force
Copy-Item -LiteralPath "$root\QUICK-START.txt" -Destination $package -Force
Compress-Archive -LiteralPath @("$package\vicepulse.asi", "$package\VicePulse-Commercials", "$package\LICENSE", "$package\QUICK-START.txt") -DestinationPath $zip -Force
Write-Host "Packaged $zip"

if (-not $Install) {
    exit 0
}
if (-not (Test-Path $mods)) {
    Write-Host "No mods folder at ${mods}: not installed."
    exit 1
}
# Only use -Install with the game closed. Preserve previous ASIs as backups.
foreach ($name in @('viceradio.asi', 'vicewave.asi', 'vicepulse.asi')) {
    $old = Join-Path $mods $name
    if (Test-Path -LiteralPath $old) {
        Rename-Item -LiteralPath $old -NewName "$name.$([Guid]::NewGuid().ToString('N')).old"
    }
}
Copy-Item -LiteralPath "$package\vicepulse.asi" -Destination $mods -Force
if (-not (Test-Path -LiteralPath (Join-Path $mods 'VicePulse-Commercials'))) {
    Copy-Item -LiteralPath "$package\VicePulse-Commercials" -Destination $mods -Recurse
}
Write-Host "Installed in $mods. Start the game. vicepulse.ini will import vicewave.ini or viceradio.ini if needed."
