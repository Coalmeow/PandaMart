# PandaMart
Money buys everything.

PandaMart is a phone app for story mode, offline. It sells vehicles, garages, homes, businesses, a drug empire, yachts, a cruise ship, guards and bribes.

Showcase: https://leering.github.io/PandaMart/

## Download

1. Press the green **Code** button on this page, then **Download ZIP**.
2. Unpack it and take the folder `PandaMart-for-VODKA`.
3. Follow `README.txt` in that folder.

You need your own copy of the game. No game files are included. NVIDIA DLSS is not included.

This build is VODKA v0.7.0 by skuza with PandaMart built in. Like VODKA, it writes the NVIDIA driver settings for the game at each start; `README.txt` says how to undo that.

## Drop-in DLL for stock VODKA

`PandaMartDLL` is PandaMart as a plugin for an unchanged VODKA v0.7.0 with Native mods enabled. Copy its `mods` folder beside `vodka.exe` and follow `PandaMartDLL/README.txt`. Its source is `PandaMartDLL/source.zip` (commit 547b594). It does not change driver settings. It is a local test build: use a separate VODKA installation from the ready-to-run edition above, and back up your saves first.

## What was tested

One game run through the package's own launcher on one PC (RTX 5080, Xbox controller): the phone opened with its photos, a house was bought for the exact price, the game saved and closed cleanly. Other PCs, keyboard and mouse, and PlayStation controllers are untested.

## Source and licences

`source/` is the complete source of the exact build in `PandaMart-for-VODKA` (commit 3a8edab), with build scripts and shader sources.

- PandaMart's own files: MIT, Copyright (c) 2026 Leering. Do what you like with them; keep the credit.
- VODKA, larp and VIctory: GPL-3.0-or-later. The program as a whole is covered by the GPL.
- Full list and credits: `PandaMart-for-VODKA/NOTICE.txt`.
