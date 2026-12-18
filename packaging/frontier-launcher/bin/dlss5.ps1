# brutalz: downloads the DLSS 5 Neural Rendering files into bin\, the same pinned files and places as "Download
# DLSS 5" on the Setup tab of launcher.cmd (bin\launcher.ps1). larp-launcher.exe starts this in a window of its own
# when DLSS 5 is switched on without them; it can also be run by hand. -Yes does not ask and does not wait at the end.
param([switch]$Yes)
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$bin = $PSScriptRoot
$zipUrl = 'https://github.com/ShyVortex/dlss-unlocked/releases/download/NR-v0.10.11/dlss-unlocked-standalone-NR-v0.10.11.zip'
$zipSha = 'CCDAEED76F8A1CF4247909B11635B79AA23A727012A7BAF867C8B4796F7488E4'
$files = @(
    @{ Member = 'OptiScaler/streamline/nvngx_dlssnr.dll'; Dir = 'dlss'; Sha = '2BC19BC09A7B89DD44F73E2AC0108FCC586E2154BDD0830F242F4F040E28789F'; What = 'signed model (RTX 50)' },
    @{ Member = 'nvngx_dlssnr.dll'; Dir = 'dlss-nr-compat'; Sha = 'CDFA6C1EC784867182164C7836F324F087B5C9F374D0C9FE46F54999FEABF3ED'; What = 'openNR FP16 build (RTX 20/30/40)' }
)
function Test-Sha([string]$path, [string]$sha) {
    (Test-Path -LiteralPath $path) -and (Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash -eq $sha
}
$code = 0
try { $Host.UI.RawUI.WindowTitle = 'brutalz: DLSS 5 files' } catch { Write-Verbose 'no window title' }
try {
    $missing = @($files | Where-Object { -not (Test-Sha (Join-Path $bin "$($_.Dir)\nvngx_dlssnr.dll") $_.Sha) })
    if (-not $missing) {
        Write-Host 'The DLSS 5 files are already installed.'
    } else {
        Write-Host 'DLSS 5 needs two files that are not in this package (745 MB, from github.com/ShyVortex/dlss-unlocked).'
        Write-Host 'They are the same pinned files VODKA installs; each is checked by its SHA-256 before it is used.'
        if (-not $Yes -and (Read-Host 'Download them now? [Y/n]') -match '^\s*n') { throw 'not downloaded: DLSS 5 stays without its files' }
        $dir = Join-Path (Split-Path $bin) 'downloads'
        New-Item -ItemType Directory -Force $dir | Out-Null
        $zip = Join-Path $dir (Split-Path -Leaf $zipUrl)
        if (-not (Test-Sha $zip $zipSha)) {
            & "$env:SystemRoot\System32\curl.exe" --fail --location --progress-bar --output "$zip.part" $zipUrl
            if ($LASTEXITCODE -ne 0) { throw "the download failed (curl $LASTEXITCODE): try again" }
            if (-not (Test-Sha "$zip.part" $zipSha)) {
                Remove-Item -LiteralPath "$zip.part" -Force
                throw 'the download is not the pinned archive (SHA-256 mismatch); it was deleted'
            }
            Move-Item -LiteralPath "$zip.part" $zip -Force
        }
        Add-Type -AssemblyName System.IO.Compression.FileSystem
        $archive = [System.IO.Compression.ZipFile]::OpenRead($zip)
        try {
            foreach ($f in $missing) {
                $entry = $archive.GetEntry($f.Member)
                if (-not $entry) { throw "$($f.Member) is not in the archive" }
                $to = Join-Path $bin $f.Dir
                New-Item -ItemType Directory -Force $to | Out-Null
                $part = Join-Path $to 'nvngx_dlssnr.dll.part'
                [System.IO.Compression.ZipFileExtensions]::ExtractToFile($entry, $part, $true)
                if (-not (Test-Sha $part $f.Sha)) {
                    Remove-Item -LiteralPath $part -Force
                    throw "the $($f.What) does not match its pinned SHA-256"
                }
                Move-Item -LiteralPath $part (Join-Path $to 'nvngx_dlssnr.dll') -Force
                Write-Host "Installed in bin\$($f.Dir): $($f.What)"
            }
        } finally { $archive.Dispose() }
        Remove-Item -LiteralPath $zip -Force
        Write-Host 'Done. With the game open, switch DLSS 5 off and on (F3 or F10); otherwise just start the game.'
    }
} catch {
    Write-Host "DLSS 5 files: $($_.Exception.Message)" -ForegroundColor Yellow
    $code = 1
}
if (-not $Yes) { [void](Read-Host 'Press Enter to close') }
exit $code
