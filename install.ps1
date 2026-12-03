param(
    [switch]$FromSource,
    [string]$InstallDir = (Join-Path $env:LOCALAPPDATA "Programs\quick-rec")
)

$ErrorActionPreference = "Stop"
$Repo = "HaoNgo232/quick-rec"
$ExeName = "quick-rec.exe"
$AssetName = "quick-rec-windows-x86_64.exe"
$TargetPath = Join-Path $InstallDir $ExeName

New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null

$Downloaded = $false
if (-not $FromSource) {
    try {
        $Release = Invoke-RestMethod -Uri "https://api.github.com/repos/$Repo/releases/latest" -Headers @{ "User-Agent" = "quick-rec-installer" }
        $Asset = $Release.assets | Where-Object { $_.name -eq $AssetName } | Select-Object -First 1
        if ($Asset) {
            Write-Host "Downloading $($Release.tag_name) from GitHub Releases..."
            Invoke-WebRequest -Uri $Asset.browser_download_url -OutFile $TargetPath
            $Downloaded = $true
        }
    } catch {
        Write-Host "No prebuilt release found yet; falling back to building from source..."
    }
}

if (-not $Downloaded) {
    if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
        throw "No prebuilt release is available and 'cargo' is not installed. Install Rust from https://rustup.rs or publish a v* release tag first."
    }
    Write-Host "Installing quick-rec from source via cargo..."
    cargo install --git "https://github.com/$Repo" --force
    $CargoBin = Join-Path $env:USERPROFILE ".cargo\bin\$ExeName"
    if (Test-Path $CargoBin) {
        Copy-Item -Path $CargoBin -Destination $TargetPath -Force
    }
}

$UserPath = [Environment]::GetEnvironmentVariable("Path", "User")
if (-not ($UserPath -split ";" | Where-Object { $_ -eq $InstallDir })) {
    $NewPath = if ([string]::IsNullOrWhiteSpace($UserPath)) { $InstallDir } else { "$UserPath;$InstallDir" }
    [Environment]::SetEnvironmentVariable("Path", $NewPath, "User")
    $env:Path = "$env:Path;$InstallDir"
    Write-Host "Added $InstallDir to User PATH."
}

if (-not (Get-Command ffmpeg -ErrorAction SilentlyContinue)) {
    Write-Warning "ffmpeg was not found in PATH. Install it with: winget install Gyan.FFmpeg"
} else {
    Write-Host "ffmpeg detected: $((Get-Command ffmpeg).Source)"
}

Write-Host "Installed Quick Rec to $TargetPath"
Write-Host "Run 'quick-rec' in a new terminal to launch."
