# KnotStar Billboards

*Furry ads for companies that should be in prison.*

![FLOAT NOW. GATORS LATER., art by yakovlev-vad](gallery/1.jpg)

The six ad boats and the five blow-up ads on the water get furry ads for made-up Leonida companies. 103 of them, with art by 76 artists.

- **Every start puts up a new set,** the ones you've seen least first.
- **No game files change.** Take the mod out and the old ads are back.
- **Every sign has its artist's name on it.** The whole list, with links, is in [BILLBOARD_CREDITS.md](BILLBOARD_CREDITS.md).

**Want all 261?** The full set has filthier slogans and lives on GitGud. 18+ only: [KnotStar Billboards on GitGud](https://gitgud.io/BredInViceCity/KnotStar-Billboards).

**Beta.** The billboards work in the real game on our test PC. The script that puts them in is new in this version, and has only been tested outside the game.

Tested on VODKA 0.9.1. We plan to focus on [Vodka Continued](https://radicle.network/nodes/iris.radicle.network/rad:z3jnQhPdrqGfy1WTBNJPwV5q1KvCt) from here on, but haven't tested this mod there yet.

## Get it going

1. Put [ViceHook](https://github.com/0x000NULL/vicehook/releases) 0.31.0 or newer in your game.
2. Download `knotstar-billboards-clean-1.0.0.zip` from the Releases page.
3. Close the game. Unzip it next to your `mods` folder, the one with `ViceHook.dll` in it, so the two `mods` folders become one.
4. Open `mods\knotstar-magazines` and double-click **Put the billboards in**.

That puts in 44 billboards, enough for four starts without a repeat. Run it again whenever you want new ones. It never goes online.

The furry launchers already come with this mod. If you use one of those, press **Put it in** on its Mods page and skip all of this.

**To take it out,** delete `knotstar-magazines.asi` and the `knotstar-magazines` folder from your mods folder.

## If it doesn't work

- **No furry ads on the water?** Look in `mods\knotstar-magazines\log.txt`. If every line says FAILED, `mods\vicerpf\vicerpf.exe` is missing.
- **"The art won't open"?** One of the files was changed. Unzip the mod again.

## What's in this repo

- `mods/knotstar-magazines`: what goes in your mods folder. The art is locked and only comes with the zip.
- `source/magazines.rs`: the plugin. The first lines say how to build it.

## Credits

- The billboards: 76 artists, all in [BILLBOARD_CREDITS.md](BILLBOARD_CREDITS.md). The characters belong to their owners.
- Mod by BredInViceCity
- ViceHook and vicerpf, by Ethan Aldrich (MIT)

Parts of this mod were made by other people. If you made something in it and want it gone, ask and we'll take the mod down.

## License

MIT for our own code. The art isn't ours to give away, so it isn't part of that. See [LICENSE](LICENSE).
