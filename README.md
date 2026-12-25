# scribe

Writes the text Diablo IV sends to a screen reader into a log file. Hover an item and its tooltip is in the log:

```
2026-12-20 00:03:12.220	DOOM GAUNTLETS OF IMITATED IMBUEMENT
2026-12-20 00:03:12.220	Legendary Gloves
2026-12-20 00:03:12.220	850 Item Power
2026-12-20 00:03:12.220	25 ( +25) Quality
2026-12-20 00:03:12.220	798 Armor
```

It is a screen reader plugin the game loads itself. It doesn't read the game's memory, send input or use the network.

The log format is in [FORMAT.md](FORMAT.md).

## Install

Close the game and install [Rust](https://rustup.rs). Then unpack the source of the
[latest release](https://github.com/StykMartin/scribe/releases) and run in its folder:

```
cargo xtask install
```

In the game's accessibility options, turn on Screen Reader and 3rd Party Screen Reader.

On Windows this needs the Visual Studio C++ Build Tools, and Windows asks whether to trust a certificate: the game only
loads a signed plugin, so scribe is signed on your PC.

On macOS it installs into CrossOver and needs mingw-w64 and osslsigncode.

Logs are in `%LOCALAPPDATA%\scribe`. In CrossOver that folder is inside the bottle; the installer prints its path.

`cargo xtask uninstall` removes the plugin (turn the two options off yourself), and `cargo xtask` lists the other commands.

## License

[AGPL-3.0](LICENSE). Not affiliated with Blizzard Entertainment. Use at your own risk.
