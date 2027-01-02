<p align="center"><img src="docs/images/banner.webp" width="100%" alt="The Sleek bar over three wallpapers: its glass takes their colours while the pill shows music, a message and the volume"></p>
<h1 align="center">Sleek</h1>
<p align="center">A new look and feel for Windows 11: a floating bar of glass islands, one pill that grows into whatever you need, and a mouse pointer to match.</p>
<p align="center"><a href="https://github.com/e-amponsah/sleek/releases/latest">Download</a> · <a href="docs/GUIDE.md">Guide</a> · <a href="CHANGELOG.md">What is new</a></p>

Sleek takes the place of the parts of Windows you touch all day: the taskbar, Start and search, Alt+Tab, the quick settings,
notifications, the clipboard, and the mouse pointer. It is one native program written in Rust: no browser engine, no background service, no account.

It is a personal version of [Smooth](https://github.com/fursonek/smooth) by fursonek and its contributors, who made nearly all of what you see here.

![Dark theme with the bar at the top: quick settings, home panel and Start below it](docs/images/dark.jpg)

## What Sleek adds to Smooth

- **A bar that keeps its balance.** The free space is the same on both sides of the middle, and panels open beside the bar without pushing anything on it.
- **Long titles scroll by** in the pill, and so do the words of a song, in time with the music. On a full bar the pill takes less room before an island has to go.
- **Straight to the music.** A click on the music card opens the browser tab that is playing, not only the window.
- **Desktops by number.** <kbd>Win</kbd>+<kbd>Ctrl</kbd>+<kbd>1</kbd>…<kbd>9</kbd> goes to that virtual desktop, once it is switched on under *Settings → Shortcuts*.
- **A pointer of its own**, described below.
- **Signs that move only when something happens.** Refresh turns while Wi-Fi networks are looked for, and a small ring goes round while
  something connects. The rest of the time nothing is drawn, so it costs nothing.

## The mouse pointer

![The settings of the mouse pointer, and its shapes in white, glass, high contrast and the accent colour](docs/images/pointer.jpg)

Solid, glass or high contrast, from half to three times the size, light, dark or in your accent colour. Switch it on under *Settings → Mouse pointer*, and it
takes the place of the Windows one in every program that does not draw its own.

- **It moves as you like:** exactly with the mouse, or gliding softly after it. Clicks always land where the mouse is.
- **It tells you things:** a small sign next to it when Caps Lock is on, when the language of the keyboard changes, and when a program uses your microphone while it is muted.
- **It gets out of the way:** it fades when it rests on a video, and comes back as soon as you move.
- **You can find it again:** shake the mouse and it grows. A ring on clicks and arrows while scrolling are there if you want them.

## What it does

- **The bar** has an island for each thing: apps, date and weather, memory, processor, disks, network and more. Drag them into order, and put the bar at any
  edge of any screen.
- **The pill** shows what matters now: music, a timer, the next event, a message, the volume, a login code to copy. Click it for the home panel, with the player,
  to-do list, notifications and calendar.
- **Start and search** find apps, files, settings and the web, and do sums.
- **Clipboard and screenshots** wait where you need them. Search what you copied, or drag a screenshot straight into a chat.
- **Alt+Tab** shows live windows. Type to filter them.
- **Quick settings** hold Wi-Fi, Bluetooth, sound, brightness and a volume for every app. The mute key of a keyboard often mutes only one microphone;
  Sleek mutes the others with it.
- **40 languages**, dark and light themes, and colours that follow your wallpaper.

![The clipboard list and a screenshot in the pill](docs/images/clipboard.jpg)

![Light theme with the bar at the bottom: weather, home panel and Start](docs/images/light.jpg)

## Getting it

You need Windows 11 on an x64 PC. Download `sleek.exe` from the [latest release](https://github.com/e-amponsah/sleek/releases/latest) and open it. It installs itself
for your account, without an administrator, and takes the place of an older version. To look at it first, without installing anything:

```
sleek.exe --try         beside the Windows taskbar, no keys taken
```

The file is not signed, so Windows may warn about it the first time. The release page has its SHA-256 sum to compare with.

When there is a new version the pill says so, and nothing is installed without your click. To remove Sleek, use *Installed apps* in Windows or `sleek.exe --uninstall`.

**If you already use Smooth:** only one of the two runs at a time. Installing Sleek copies the settings of Smooth, unless Sleek
already has its own, and leaves the originals where they are.

## Your taskbar always comes back

Sleek changes no system file and needs no administrator rights. If it quits or crashes, a tiny second process puts the Windows taskbar and mouse pointer back.
If all else fails, run `sleek.exe --restore`.

## Shortcuts

| Keys | |
|---|---|
| <kbd>Win</kbd> | Start and search |
| <kbd>Win</kbd>+<kbd>1</kbd>…<kbd>9</kbd> | that app on the bar |
| <kbd>Win</kbd>+<kbd>A</kbd> | quick settings |
| <kbd>Win</kbd>+<kbd>N</kbd> | home panel, with the notifications |
| <kbd>Win</kbd>+<kbd>V</kbd> | what you copied |
| <kbd>Alt</kbd>+<kbd>Tab</kbd> | windows |
| wheel over the pill | volume |

[The guide](docs/GUIDE.md) has all of them, and tips for the settings.

## Privacy

There is no telemetry and no account. A few times a day Sleek asks GitHub whether there is a new version, which you can switch off. Weather, lyrics, calendars and
the rest only use the network once you switch them on. [The guide](docs/GUIDE.md#privacy) says what goes where.

## Building it

Get [Rust](https://rustup.rs) and the Visual Studio C++ build tools, then run `cargo build --release`. The program is then `target\release\sleek.exe`.
[docs/DESIGN.md](docs/DESIGN.md) explains how it works.

## Credit and licence

Sleek is built on [Smooth](https://github.com/fursonek/smooth), copyright of fursonek and its contributors. Like Smooth it is free software under the
[GNU GPL, version 3](LICENSE); `motion`, `shapes` and `compose` can also be used under MIT or Apache 2.0. The shapes of the mouse pointer and
the feel of its gliding come from [Glide](https://github.com/fr4gout/glide) by fr4gout, under the [MIT licence](docs/licences/glide.txt). Weather data by [Open-Meteo](https://open-meteo.com), CC BY 4.0.

Sleek is an independent project, not affiliated with or endorsed by Smooth or Microsoft. Windows is a trademark of Microsoft.
