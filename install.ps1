param([switch]$Studio)

$ErrorActionPreference = "Stop"

$IsStudio = $Studio -or ($env:CODESTEP_APP -eq "studio")
$AppName = if ($IsStudio) { "codestep-studio" } else { "codestep" }
$DisplayName = if ($IsStudio) { "CodeStep Studio" } else { "CodeStep" }
$ExeName = "$AppName.exe"

$Repo = "saeedhosam/codestep"
$InstallDir = if ($env:CODESTEP_INSTALL_DIR) { $env:CODESTEP_INSTALL_DIR } else { Join-Path $env:LOCALAPPDATA "CodeStep\bin" }

$Tag = if ($env:CODESTEP_VERSION) {
    $env:CODESTEP_VERSION
} else {
    $Latest = Invoke-RestMethod -Uri "https://api.github.com/repos/$Repo/releases/latest"
    $Latest.tag_name
}
if (-not $Tag) { throw "Could not determine latest CodeStep release tag." }

$Archive = "$AppName-$Tag-x86_64-windows.zip"
$Url = "https://github.com/$Repo/releases/download/$Tag/$Archive"
$ShaUrl = "$Url.sha256"
$TmpDir = Join-Path ([System.IO.Path]::GetTempPath()) ("$AppName-" + [System.Guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Force -Path $TmpDir | Out-Null

try {
    Write-Host "Downloading $DisplayName $Tag ($Archive)..."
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
    $Exe = Get-ChildItem -Path $TmpDir -Recurse -Filter $ExeName | Select-Object -First 1
    if (-not $Exe) {
        throw "Could not find $ExeName inside $Archive."
    }
    Copy-Item $Exe.FullName (Join-Path $InstallDir $ExeName) -Force

    $UserPath = [Environment]::GetEnvironmentVariable("Path", "User")
    $Entries = @()
    if ($UserPath) {
        $Entries = $UserPath.Split(';', [System.StringSplitOptions]::RemoveEmptyEntries)
    }
    if ($Entries -notcontains $InstallDir) {
        $NewPath = ($Entries + $InstallDir) -join ';'
        [Environment]::SetEnvironmentVariable("Path", $NewPath, "User")
        Write-Host "Added $InstallDir to your user PATH (restart your terminal to use '$AppName')."
    }
    Write-Host "Installed $ExeName to $InstallDir\$ExeName"
} finally {
    Remove-Item -Path $TmpDir -Recurse -Force -ErrorAction SilentlyContinue
}
