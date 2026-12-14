# Run from the repository root on the Windows runner. The ZIP must be the same
# one that players receive. Use a separate working directory for each process.
$ErrorActionPreference = 'Stop'
$zip = @(Get-Item 'Black-Ice-*-Windows-x64.zip')
if ($zip.Count -ne 1) { throw 'Expected a single portable game ZIP' }
$root = Join-Path $env:RUNNER_TEMP 'release-check'
Expand-Archive -LiteralPath $zip[0].FullName -DestinationPath $root
$dir = Join-Path $root 'Black Ice'
$game = Join-Path $dir 'Black Ice.exe'
if (!(Test-Path -LiteralPath $game)) { throw 'Missing game executable' }
$assets = Get-ChildItem -File assets
foreach ($file in $assets) {
    $copy = Join-Path $dir "assets/$($file.Name)"
    if ((Get-FileHash $copy).Hash -ne (Get-FileHash $file.FullName).Hash) {
        throw "Content mismatch for $($file.Name)"
    }
}
Write-Host "Verified $($assets.Count) runtime assets from the ZIP."
$env:WGPU_BACKEND = 'dx12'
$env:WGPU_SETTINGS_PRIO = 'webgpu'
$env:ICE_RECOVERY = '1'
$env:ICE_CAPTURE = (New-Item -ItemType Directory -Path "$root/scratch").FullName
$slot = Join-Path $env:ICE_CAPTURE 'test-checkpoint.txt'
foreach ($phase in 'restore','resume') {
    $cwd = (New-Item -ItemType Directory -Path "$root/$phase").FullName
    $log = "$cwd/game.log"
    $p = Start-Process -FilePath $game -WorkingDirectory $cwd -RedirectStandardError $log -PassThru
    if (!$p.WaitForExit(300000)) { $p.Kill(); throw "Timed out on $phase" }
    $p.WaitForExit()
    $expected = if ($phase -eq 'restore') { 'F2 recovery' } else { 'disk resume' }
    Get-Content $log -Tail 18
    if ($p.ExitCode -ne 0) { throw "Exit $($p.ExitCode) during $phase" }
    if (!(Select-String -LiteralPath $log -SimpleMatch "Mara choice available after $expected" -Quiet)) {
        throw "Did not reach the final choice after $expected"
    }
    if (!(Test-Path -LiteralPath $slot) -or !(Select-String -LiteralPath $slot -Pattern '^BLACK-ICE-1 0 1 1 1 1 7 7 2 ' -Quiet)) {
        throw "Missing or invalid checkpoint after $phase"
    }
    if (Select-String -LiteralPath $log -Pattern 'panicked|Failed to load asset|Cannot save checkpoint' -Quiet) {
        throw "Unexpected runtime error during $phase"
    }
}
# GPU readbacks can drain after shutdown on software DirectX. The in-game
# assertions above check the actual outcome, not the arrival of a PNG.
Write-Host 'Passed both recovery paths across separate Windows processes.'
