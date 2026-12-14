# PandaMart v2.1
Money buys everything.

PandaMart is a phone app for story mode, offline. It sells vehicles, garages, homes, businesses, a drug empire, yachts, a cruise ship, guards and bribes.

[View the showcase](https://leering.github.io/PandaMart/)

## [Download PandaMart v2.1](https://github.com/Leering/PandaMart/archive/refs/tags/v2.1.zip)

Use stock [VODKA](https://github.com/skuza-oss/vodka) with Native mods enabled. This DLL was tested with VODKA v0.7.0 and game build 1794606036 in offline story mode.

1. Close the game and back up your saves and configuration.
2. If you're upgrading, move `phonemod-v2.dll` and any older PandaMart plugins (`phonemod.dll` or `phonemod.asi`) out of your mods folders. Keep `phonemod-saves` and any custom `pandamart.ini`.
3. Unpack the ZIP. Copy `PandaMartDLL/mods` beside `vodka.exe` and let the folders merge. Choose **Skip** if asked to replace your custom `pandamart.ini`. Keep only `phonemod-v2.1.dll` enabled for PandaMart.
4. Load story mode, open the phone and press **Y** on its home screen.

[Installation and troubleshooting](PandaMartDLL/README.txt) covers older saves and the standalone ViceHook conflict. The old ready-to-run edition already includes PandaMart. Installing the DLL there can load the mod twice.

You need your own game and VODKA installation. The package includes no game, VODKA or NVIDIA binaries. The DLL leaves driver settings alone.

## Phone display fix in v2.1

Switching tabs could briefly put a second, upright copy of PandaMart over the phone. The app now keeps the page on the phone while the next tab loads. The backup window still opens if the phone display stops updating.

If you previously added `PHONEMOD_WINDOW` to `phonemod.ini`, remove that line to restore automatic switching. Even `PHONEMOD_WINDOW=0` forces the separate window.

## If VISE reports `game ui phone: unavailable`

Save `vise.log` and `phonemod.log` from the same launch before restarting. The message describes VISE's phone features. Check whether PandaMart opens with **Y** on the phone home screen.

If the log says `cleared=0 text=0`, close the game and try adding `LARP_SHOP_PHONE_GRIDAPP=0` to `mods/phonemod.ini` beside the DLL. Create the file if needed. This hides PandaMart's icon. **Y** still works with PandaMart alone. The two mods also share other phone functions, so this test may leave the conflict in place. Remove the line to restore the icon.

If PandaMart still fails to open, test with only PandaMart enabled in stock VODKA. Include both logs and your mod versions when reporting a conflict.

## Vehicle fixes included from v2

- PandaMart checks for a free garage space before charging. It now ignores parking reserved for background vehicles.
- If a delivered Coquette D10 matches the known missing-wheel and front bumper issue, stay nearby for a few seconds. The factory repair can change its paint and plate.

If you already paid for a missing vehicle, check **My Vehicles → Garage** before spending again. Buying a garage does not move an earlier purchase into it.

## Source and licences

[Download the matching source](PandaMartDLL/source.zip) for build `2ad6c62`, including build scripts and shaders. [SHA-256 checksums](PandaMartDLL/SHA256SUMS.txt) cover the packaged files.

- Leering holds the 2026 copyright on PandaMart's own files and licenses them under the MIT licence.
- VODKA, larp and VIctory use GPL-3.0-or-later. The combined work is covered by the GPL.
- See the [full credits and licence notices](PandaMartDLL/NOTICE.txt).
