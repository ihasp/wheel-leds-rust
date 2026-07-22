# G-Wheel Leds

This is a rust rewrite of [wheel-leds](https://github.com/Rishon/wheel-leds)

Drives the shift-light LEDs on a Logitech **G29 / G920 / G923** wheel from **Forza Horizon 6** telemetry.

## Requirements

- Windows
- Logitech G29, G920, or G923 wheel

## Setup

- connect the wheel
- run the exe after setup

- In Forza, enable telemetry:
  - **Settings → HUD and Gameplay → Data Out**
  - Data Out: **ON**
  - IP Address: `127.0.0.1`
  - IP Port: `5300`

## Build

To build the app you have to have velopack installed
Use provided build script from `scripts/` to build it

## Run

Its build with velopack, install it from github's releases and run

## License

This project is licensed under the MIT License - see [`LICENSE`](LICENSE).
