# Checksum-verifying Windows PowerShell installer for stillgate release zip archives.
[CmdletBinding()]
param(
    [string]$Version = $(if ($env:STILLGATE_VERSION) { $env:STILLGATE_VERSION } else { "latest" }),
    [string]$InstallDir = $(if ($env:STILLGATE_INSTALL_DIR) { $env:STILLGATE_INSTALL_DIR } else { Join-Path $env:LOCALAPPDATA "stillgate\bin" })
)

$ErrorActionPreference = "Stop"
$Repo = "david-engelmann/stillgate"
$Bin = "stillgate"
$Target = "x86_64-pc-windows-msvc"

if ($Version -eq "latest") {
    $ApiUrl = if ($env:STILLGATE_RELEASES_API) { $env:STILLGATE_RELEASES_API } else { "https://api.github.com/repos/$Repo/releases/latest" }
    $Headers = @{ "User-Agent" = "stillgate-installer" }
    if ($env:GITHUB_TOKEN -and $ApiUrl -like "https://api.github.com/*") {
        $Headers["Authorization"] = "Bearer $($env:GITHUB_TOKEN)"
    }
    $Release = Invoke-RestMethod -Uri $ApiUrl -Headers $Headers
    $Tag = $Release.tag_name
} elseif ($Version.StartsWith("v")) {
    $Tag = $Version
} else {
    $Tag = "v$Version"
}

if ([string]::IsNullOrWhiteSpace($Tag) -or $Tag -notmatch "^v[A-Za-z0-9._+-]+$") {
    throw "stillgate install error, invalid release tag '$Tag'"
}

$Archive = "$Bin-$Tag-$Target.zip"
$BaseUrl = if ($env:STILLGATE_RELEASE_BASE_URL) { $env:STILLGATE_RELEASE_BASE_URL } else { "https://github.com/$Repo/releases/download/$Tag" }
$TmpDir = Join-Path ([System.IO.Path]::GetTempPath()) ("stillgate-install-" + [System.Guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Path $TmpDir | Out-Null

try {
    $ArchivePath = Join-Path $TmpDir $Archive
    $ChecksumPath = Join-Path $TmpDir "$Archive.sha256"

    Invoke-WebRequest -Uri "$BaseUrl/$Archive" -OutFile $ArchivePath -UseBasicParsing
    Invoke-WebRequest -Uri "$BaseUrl/$Archive.sha256" -OutFile $ChecksumPath -UseBasicParsing

    $Expected = ((Get-Content -Raw -Path $ChecksumPath).Trim() -split "\s+")[0].ToLowerInvariant()
    if ([string]::IsNullOrWhiteSpace($Expected)) {
        throw "stillgate install error, checksum file $Archive.sha256 is empty"
    }

    $Actual = (Get-FileHash -Path $ArchivePath -Algorithm SHA256).Hash.ToLowerInvariant()
    if ($Expected -ne $Actual) {
        throw "stillgate install error, SHA-256 mismatch for $Archive (expected $Expected, got $Actual)"
    }

    $ExtractDir = Join-Path $TmpDir "extracted"
    Expand-Archive -Path $ArchivePath -DestinationPath $ExtractDir -Force

    New-Item -ItemType Directory -Path $InstallDir -Force | Out-Null
    Copy-Item -Path (Join-Path $ExtractDir "$Bin.exe") -Destination (Join-Path $InstallDir "$Bin.exe") -Force

    Write-Output "installed $Bin ($Tag, $Target) to $(Join-Path $InstallDir "$Bin.exe")"
} finally {
    if (Test-Path $TmpDir) {
        Remove-Item -Recurse -Force $TmpDir
    }
}
