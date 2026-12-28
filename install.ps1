# ctxscrub installer (Windows): downloads the latest GitHub release,
# verifies SHA256SUMS.txt, installs to $env:CTXSCRUB_INSTALL_DIR or
# $HOME\.local\bin.
$ErrorActionPreference = "Stop"
$Repo = "xiaoyuzhou21/ctxscrub"
$InstallDir = if ($env:CTXSCRUB_INSTALL_DIR) { $env:CTXSCRUB_INSTALL_DIR } else { Join-Path $HOME ".local\bin" }
$Release = Invoke-RestMethod "https://api.github.com/repos/$Repo/releases/latest"
$Tag = $Release.tag_name
$Archive = "ctxscrub-$Tag-windows-x86_64.zip"
$Base = "https://github.com/$Repo/releases/download/$Tag"
$Tmp = Join-Path ([IO.Path]::GetTempPath()) ("ctxscrub-" + [Guid]::NewGuid())
New-Item -ItemType Directory -Path $Tmp | Out-Null
try {
    Write-Host "downloading $Archive ($Tag)..."
    Invoke-WebRequest "$Base/$Archive" -OutFile (Join-Path $Tmp $Archive)
    Invoke-WebRequest "$Base/SHA256SUMS.txt" -OutFile (Join-Path $Tmp "SHA256SUMS.txt")
    $Expected = (Get-Content (Join-Path $Tmp "SHA256SUMS.txt") |
        Where-Object { $_ -match [regex]::Escape($Archive) } |
        ForEach-Object { ($_ -split '\s+')[0] })
    $Actual = (Get-FileHash (Join-Path $Tmp $Archive) -Algorithm SHA256).Hash.ToLower()
    if ($Actual -ne $Expected.ToLower()) { throw "SHA256 mismatch for $Archive" }
    Expand-Archive (Join-Path $Tmp $Archive) -DestinationPath $Tmp -Force
    New-Item -ItemType Directory -Path $InstallDir -Force | Out-Null
    Copy-Item (Join-Path $Tmp "ctxscrub-$Tag-windows-x86_64\ctxscrub.exe") (Join-Path $InstallDir "ctxscrub.exe") -Force
    Write-Host "installed: $InstallDir\ctxscrub.exe"
    & (Join-Path $InstallDir "ctxscrub.exe") --version
} finally {
    Remove-Item $Tmp -Recurse -Force -ErrorAction SilentlyContinue
}
