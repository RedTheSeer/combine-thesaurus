# Combine Thesaurus

Put in two words. Get a map of the words that live where they collide.

![The map for velvet and thunder, an opened card, and the dark version](docs/screens.png)

*Velvet + thunder* gives you **panther**. *Funeral + party* gives you **last respects**. *Butcher + lullaby* gives you **massacre**.

It runs on Android, Windows and Linux, entirely offline. Nothing you type goes anywhere.

![The same thing on Windows and Linux](docs/desktop.png)

## What it does

- Tap any word to open its meaning, how to say it, and an example sentence.
- Words are sorted by whether they lean towards your first word, your second, or hold both at once.
- It welds new words together too, and says what they mean: **ghostlyric** (*a lyric that sounds ghostly read aloud*), **lullaughter** (lullaby + slaughter), **democtor** (*the kind of doctor who brings a democracy to a wedding*). Those have a dashed edge, so you never mistake them for real ones.
- It reads spelling by sound. "Sikology" gets you psychology.
- **Add to dictionary** keeps a word. Your own words get learned: you can type them, pair them, and they turn up in later maps. You can write your own meanings too.
- **Again** shakes the same pair for different words. **Pair this word** throws a result back in.

## Get it

From the Releases page:

| | Download | Needs |
| --- | --- | --- |
| **Android** | `Combine-Thesaurus.apk` | Android 7 or newer. Open it and allow the install when asked. |
| **Windows** | `Combine-Thesaurus-Windows.exe` | Windows 7 or newer, 32 or 64-bit. Nothing to install, just run it. |
| **Linux** | `Combine-Thesaurus-Linux.tar.gz` | 64-bit PC, any distro, with X11 or XWayland. Unpack and run `combine-thesaurus`. `install.sh` adds it to your menu if you want. |

Windows may warn that it doesn't recognise the program, because it isn't signed by a company. Choose **More info**, then **Run anyway**.

## How light is it?

Each download is about 13 MB, and nearly all of that is the dictionary. The desktop version is one file with no installer, no browser hiding inside it and no libraries to fetch. Measured while running, it uses a steady 8.4 MB of memory on Windows and about 4 MB on Linux. On Linux it was also checked for processor use while it sits there: none.

## Licence

**The app and its code are free for non-commercial use only**, under the [PolyForm Noncommercial License 1.0.0](LICENSE). Use it, change it and share it for anything that isn't commercial, and keep the notice at the top of the licence. For commercial use, ask first.

**The dictionary file, `data/words.bin`, is separate.** It's built from share-alike sources, so it is under CC BY-SA 4.0. Credits and details are in [data/README.md](data/README.md).

The Lexend typeface inside the app is under the SIL Open Font License, and the desktop version's phonetic letters come from DejaVu Sans. Every other notice is in [licences](licences).

## How it's put together

| Folder or file | What's in it |
| --- | --- |
| `rs/` | The Rust: dictionary reader, spelling, pairing, made-up words, pronunciation |
| `app/` | The phone's screen (one HTML page) and the small Java shell Android needs to start |
| `desktop/` | The Windows and Linux app: its own drawing, its own text, no toolkit |
| `data/words.bin` | The dictionary |
| `get-data.sh`, `prep.py` | How the dictionary was made |

## Build it

On Ubuntu 24.04:

```sh
sudo apt install rustc-1.97 cargo-1.97 rust-1.97-src clang lld aapt apksigner zipalign \
  dalvik-exchange android-sdk-platform-23 default-jdk-headless zip
./build-rust.sh
KEY_PASS=pick-a-password ./build-apk.sh
```

For Windows and Linux: `sudo apt install gcc-mingw-w64-i686 musl-tools python3-pil python3-cairocffi`, then `./build-desktop.sh`.

The first Android build makes its own signing key, `key.jks`. Git ignores it. Keep yours private, and keep a backup, because updates only install over an app signed with the same key.

To try pairs without a phone: `cd rs && cargo run --release --example try velvet thunder`

## Credits

Idea and design by RedTheSeer. Code written with Claude.
