# Windows: compila y arma el .zip. Se ejecuta en PowerShell.
$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
$v = (Select-String -Path Cargo.toml -Pattern '^version = "(.*)"').Matches[0].Groups[1].Value
$n = "esteno-$v-windows"
cargo build --release --target-dir target
if ($LASTEXITCODE -ne 0) { exit 1 }
Remove-Item -Recurse -Force "target/$n" -ErrorAction SilentlyContinue
New-Item -ItemType Directory "target/$n" | Out-Null
Copy-Item target/release/esteno.exe, COMO-FUNCIONA.md "target/$n"
Copy-Item idiomas/*/LICENCIA-cmudict.txt "target/$n"
Copy-Item instalador/LEEME-windows.txt "target/$n/LEEME.txt"
Compress-Archive -Force "target/$n" "$n.zip"
Write-Output "Listo: $n.zip"
