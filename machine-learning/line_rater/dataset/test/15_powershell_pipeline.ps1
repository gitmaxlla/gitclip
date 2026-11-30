param(
    [Parameter(Mandatory = $true)]
    [string]$LogRoot,
    [int]$TopCount = 10,
    [int]$MinSizeMB = 5,
    [string]$Extension = '.log'
)

$minBytes = $MinSizeMB * 1MB
$outputItems = @()

if (-not (Test-Path -Path $LogRoot)) {
    Write-Output "Directory not found"
    exit 1
}

$files = Get-ChildItem -Path $LogRoot -Recurse -File
$filtered = $files |
    Where-Object { $_.Extension -eq $Extension -and $_.Length -gt $minBytes } |
    Sort-Object -Property LastWriteTime -Descending |
    Select-Object -First $TopCount FullName, Length, LastWriteTime

foreach ($entry in $filtered) {
    $outputItems += $entry
}

$outputItems
