param([ValidateSet("wakeup","residency","verify","compare")][string]$Mode="wakeup")
$ErrorActionPreference = "Stop"
Push-Location $PSScriptRoot
try {
    $command = if ($Mode -eq "verify") { "bash verify.sh" } else { "cargo run --offline --release --example $Mode" }
    $setup = 'export RUSTUP_HOME=~/timer-env/rustup CARGO_HOME=~/timer-env/cargo PATH=~/timer-env/cargo/bin:/usr/bin:/bin; '
    wsl.exe -d Ubuntu --exec bash -c ($setup + $command)
    if ($LASTEXITCODE -ne 0) { throw "WSL exit code $LASTEXITCODE" }
} finally { Pop-Location }
