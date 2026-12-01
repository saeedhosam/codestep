$ErrorActionPreference = "Stop"

$Repo = "saeedhosam/codestep"
$InstallDir = if ($env:CODESTEP_INSTALL_DIR) { $env:CODESTEP_INSTALL_DIR } else { Join-Path $env:LOCALAPPDATA "CodeStep\bin" }

$Releases = Invoke-RestMethod -Uri "https://api.github.com/repos/$Repo/releases"
$Tag = if ($env:CODESTEP_VERSION) { $env:CODESTEP_VERSION } else { $Releases[0].tag_name }
if (-not $Tag) { throw "Could not determine latest CodeStep release tag." }

$Archive = "codestep-$Tag-x86_64-windows.zip"
$Url = "https://github.com/$Repo/releases/download/$Tag/$Archive"
$ShaUrl = "$Url.sha256"
$TmpDir = Join-Path ([System.IO.Path]::GetTempPath()) ("codestep-" + [System.Guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Force -Path $TmpDir | Out-Null

try {
    Write-Host "Downloading CodeStep $Tag ($Archive)..."
    $ZipPath = Join-Path $TmpDir $Archive
    $ShaPath = Join-Path $TmpDir "$Archive.sha256"
    Invoke-WebRequest -Uri $Url -OutFile $ZipPath
    Invoke-WebRequest -Uri $ShaUrl -OutFile $ShaPath

    $ExpectedSha = ((Get-Content $ShaPath -Raw).Trim() -split '\s+')[0].ToLower()
    $ActualSha = (Get-FileHash $ZipPath -Algorithm SHA256).Hash.ToLower()
    if ($ExpectedSha -ne $ActualSha) {
        throw "SHA-256 checksum mismatch for $Archive (expected $ExpectedSha, got $ActualSha)"
    }
    Write-Host "Verified SHA-256 checksum."

    Expand-Archive -Path $ZipPath -DestinationPath $TmpDir -Force

    New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
    $Exe = Get-ChildItem -Path $TmpDir -Recurse -Filter "codestep.exe" | Select-Object -First 1
    Copy-Item $Exe.FullName (Join-Path $InstallDir "codestep.exe") -Force

    $UserPath = [Environment]::GetEnvironmentVariable("Path", "User")
    $Entries = @()
    if ($UserPath) {
        $Entries = $UserPath.Split(';', [System.StringSplitOptions]::RemoveEmptyEntries)
    }
    if ($Entries -notcontains $InstallDir) {
        $NewPath = ($Entries + $InstallDir) -join ';'
        [Environment]::SetEnvironmentVariable("Path", $NewPath, "User")
        Write-Host "Added $InstallDir to your user PATH (restart your terminal to use 'codestep')."
    }
    Write-Host "Installed codestep.exe to $InstallDir\codestep.exe"
} finally {
    Remove-Item -Path $TmpDir -Recurse -Force -ErrorAction SilentlyContinue
}
