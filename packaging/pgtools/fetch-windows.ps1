# Takes pg_dump, pg_restore, psql and only the DLLs they import from the official EDB binaries.
# Usage: pwsh packaging/pgtools/fetch-windows.ps1 app/src-tauri/pgtools [-Archive win.zip]
param([Parameter(Mandatory)][string]$Out, [string]$Archive)
$ErrorActionPreference = 'Stop'

$pin = @{}
Get-Content "$PSScriptRoot/version.env" | Where-Object { $_ -match '^(\w+)=(.+)$' } |
  ForEach-Object { $pin[$Matches[1]] = $Matches[2].Trim() }
$work = Join-Path ([IO.Path]::GetTempPath()) "mamutesql-pgtools-$PID"
New-Item -ItemType Directory -Force $work, $Out | Out-Null

if (-not $Archive) {
  $Archive = Join-Path $work 'pg.zip'
  $url = "https://get.enterprisedb.com/postgresql/postgresql-$($pin.PG_WINDOWS_BUILD)-windows-x64-binaries.zip"
  & curl.exe -fsSL -o $Archive $url
}
$hash = (Get-FileHash $Archive -Algorithm SHA256).Hash
if ($hash -ne $pin.PG_WINDOWS_SHA256) {
  throw "checksum of $Archive is $hash, expected $($pin.PG_WINDOWS_SHA256)"
}

$files = 'pg_dump.exe', 'pg_restore.exe', 'psql.exe', 'libpq.dll', 'libintl-8.dll',
  'libiconv-2.dll', 'libssl-3-x64.dll', 'libcrypto-3-x64.dll', 'liblz4.dll', 'libzstd.dll'
$members = @($files | ForEach-Object { "pgsql/bin/$_" })
$members += 'pgsql/server_license.txt', 'pgsql/commandlinetools_3rd_party_licenses.txt'
& "$env:SystemRoot\System32\tar.exe" -xf $Archive -C $work @members
Copy-Item "$work/pgsql/bin/*", "$work/pgsql/*.txt" $Out -Force
# The programs need the Visual C++ runtime, which a fresh Windows may lack.
Copy-Item "$env:SystemRoot\System32\vcruntime140.dll" $Out -Force
Remove-Item -Recurse -Force $work

foreach ($tool in 'pg_dump', 'pg_restore', 'psql') {
  & "$Out/$tool.exe" --version
  if ($LASTEXITCODE -ne 0) { throw "$tool does not start from $Out (exit $LASTEXITCODE)" }
}
