$ErrorActionPreference = "Stop"
$Repo = "Bigyohann/ungravity"
$InstallDir = Join-Path $env:LOCALAPPDATA "Ungravity\bin"
New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null

$Url = "https://github.com/$Repo/releases/latest/download/ungravity-x86_64-pc-windows-msvc.zip"
$ZipPath = Join-Path $env:TEMP "ungravity-cli.zip"

Write-Host "Downloading Ungravity CLI..."
Invoke-WebRequest -Uri $Url -OutFile $ZipPath
Expand-Archive -Path $ZipPath -DestinationPath $InstallDir -Force
Remove-Item $ZipPath -Force

$UserPath = [Environment]::GetEnvironmentVariable("Path", "User")
if ($UserPath -notlike "*$InstallDir*") {
    [Environment]::SetEnvironmentVariable("Path", "$UserPath;$InstallDir", "User")
}

Write-Host "Installed ungravity.exe to $InstallDir"
Write-Host "Restart your terminal and run: ungravity doctor"
