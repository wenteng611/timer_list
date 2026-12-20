param([ValidateSet("wakeup","residency","verify","compare","qemu")][string]$Mode="wakeup")
$ErrorActionPreference = "Stop"
Push-Location $PSScriptRoot
try {
    $command = switch ($Mode) {
        "verify" { "bash verify.sh" }
        "qemu" { "bash baremetal/test.sh build" }
        default { "cargo run --offline --release --example $Mode" }
    }
    $setup = 'export RUSTUP_HOME=~/timer-env/rustup CARGO_HOME=~/timer-env/cargo PATH=~/timer-env/cargo/bin:/usr/bin:/bin; '
    wsl.exe -d Ubuntu --exec bash -c ($setup + $command)
    if ($LASTEXITCODE -ne 0) { throw "WSL exit code $LASTEXITCODE" }
    if ($Mode -eq "qemu") {
        wsl.exe -d Ubuntu-20.04 --exec bash baremetal/test.sh run
        if ($LASTEXITCODE -ne 0) { throw "QEMU exit code $LASTEXITCODE" }
    }
} finally { Pop-Location }
