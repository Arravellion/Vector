param(
    [ValidateRange(5,600)][int]$Seconds = 30,
    [ValidateSet('Idle','Hover','Drag','All')][string]$Mode = 'Idle',
    [switch]$CopyReport
)
if ($Mode -eq 'All' -or $CopyReport) {
    $modes = if ($Mode -eq 'All') { 'Idle','Hover','Drag' } else { $Mode }
    $results = foreach ($stage in $modes) {
        if ($Mode -eq 'All') {
            Write-Host "Siapkan $stage dalam 5 detik. Pengukuran berlangsung $Seconds detik."
            Start-Sleep -Seconds 5
        }
        & $PSCommandPath -Mode $stage -Seconds $Seconds
    }
    if ($CopyReport) { $results | ConvertTo-Json | Set-Clipboard }
    $results
    return
}
$ErrorActionPreference = 'Stop'
$process = Get-Process -Name Vector,vector-clip -ErrorAction SilentlyContinue | Select-Object -First 1
if (!$process) { throw 'Buka Vector.exe terlebih dahulu.' }
$process.Refresh()
$cpuStart = $process.TotalProcessorTime.TotalSeconds
$clock = [Diagnostics.Stopwatch]::StartNew()
$lastTime = 0.0
$lastCpu = $cpuStart
$peakCpu = 0.0
$samples = for ($i = 0; $i -lt $Seconds; $i++) {
    Start-Sleep -Seconds 1
    $process.Refresh()
    if ($process.HasExited) { throw 'VECTOR sudah ditutup.' }
    $now = $clock.Elapsed.TotalSeconds
    $currentCpu = $process.TotalProcessorTime.TotalSeconds
    $peakCpu = [Math]::Max($peakCpu, (100.0 * ($currentCpu - $lastCpu) / ($now - $lastTime) / [Environment]::ProcessorCount))
    $lastCpu = $currentCpu
    $lastTime = $now
    $process.WorkingSet64 / 1MB
}
$elapsed = $clock.Elapsed.TotalSeconds
$cpu = $process.TotalProcessorTime.TotalSeconds - $cpuStart
$privateSet = Get-CimInstance -ClassName Win32_PerfRawData_PerfProc_Process -Filter "IDProcess=$($process.Id)" -ErrorAction SilentlyContinue | Select-Object -First 1

$memory = $samples | Measure-Object -Average -Maximum
[pscustomobject]@{
    Mode = $Mode
    PID = $process.Id
    StartWorkingSetMiB = [math]::Round($samples[0], 2)
    EndWorkingSetMiB = [math]::Round($samples[-1], 2)
    Seconds = [math]::Round($elapsed, 1)
    AvgWorkingSetMiB = [math]::Round($memory.Average, 2)
    PeakSampleMiB = [math]::Round($memory.Maximum, 2)
    PrivateWorkingSetMiB = if ($null -ne $privateSet.WorkingSetPrivate) { [math]::Round($privateSet.WorkingSetPrivate / 1MB, 2) }
    PrivateCommitMiB = [math]::Round($process.PrivateMemorySize64 / 1MB, 2)
    PeakCpuPercent1s = [Math]::Round($peakCpu, 3)
    AvgCpuPercent = [math]::Round(100 * $cpu / $elapsed / [Environment]::ProcessorCount, 3)
}
