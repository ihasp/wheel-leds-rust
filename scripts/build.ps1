$ErrorActionPreference = 'Stop'

Set-Location "$PSScriptRoot/../source"

cargo build --release

vpk pack -y -u wheel-leds -v 1.0.0 -p target/release -e gwheel-leds-rust.exe -o ../releases
