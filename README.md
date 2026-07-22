# G-Wheel Leds

This is a rust rewrite of [wheel-leds](https://github.com/Rishon/wheel-leds)

Drives the shift-light LEDs on a Logitech **G29 / G920 / G923** wheel from **Forza Horizon 6** telemetry.

## Requirements

- Windows
- Logitech G29, G920, or G923 wheel

## Setup

There are 2 ways of setting this up, you can:

- just run the .exe
- set this up with game launch

1. Clone this repo anywhere.
2. In Forza, enable telemetry:
   - **Settings → HUD and Gameplay → Data Out**
   - Data Out: **ON**
   - IP Address: `127.0.0.1`
   - IP Port: `5300`

## Run

### With Steam

Set the game's Steam launch option to:

```
wscript "C:\path\to\wheel-leds\steam_launcher.vbs" %command%
```

The LED script starts with the game and shuts down when you quit.

## License

This project is licensed under the MIT License - see [`LICENSE`](LICENSE).
