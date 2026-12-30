param([ValidateRange(5,600)][int]$Seconds = 30)
$ErrorActionPreference = 'Stop'
$process = Get-Process -Name Relay,relay-clip -ErrorAction SilentlyContinue | Select-Object -First 1
if (!$process) { throw 'Buka Relay.exe terlebih dahulu.' }
$process.Refresh()
$cpuStart = $process.TotalProcessorTime.TotalSeconds
$clock = [Diagnostics.Stopwatch]::StartNew()
$samples = for ($i = 0; $i -lt $Seconds; $i++) {
    Start-Sleep -Seconds 1
    $process.Refresh()
    if ($process.HasExited) { throw 'Relay sudah ditutup.' }
    $process.WorkingSet64 / 1MB
}
$cpu = $process.TotalProcessorTime.TotalSeconds - $cpuStart
$memory = $samples | Measure-Object -Average -Maximum
[pscustomobject]@{
    PID = $process.Id
    Seconds = [math]::Round($clock.Elapsed.TotalSeconds, 1)
    AvgWorkingSetMiB = [math]::Round($memory.Average, 2)
    PeakSampleMiB = [math]::Round($memory.Maximum, 2)
    PrivateMiB = [math]::Round($process.PrivateMemorySize64 / 1MB, 2)
    AvgCpuPercent = [math]::Round(100 * $cpu / $clock.Elapsed.TotalSeconds / [Environment]::ProcessorCount, 3)
}
