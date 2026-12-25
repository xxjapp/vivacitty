<p align="center">
    <img width="200" alt="vivacitty Logo" src="extra/logo/vivacitty-term.svg">
</p>

<h1 align="center">vivacitty - a fork of Alacritty</h1>

<p align="center">
  <img alt="Alacritty - A fast, cross-platform, OpenGL terminal emulator"
       src="https://raw.githubusercontent.com/alacritty/alacritty/master/extra/promo/alacritty-readme.png">
</p>

## About

vivacitty is a modern terminal emulator that comes with sensible defaults, but
allows for extensive [configuration](#configuration). It is a personal fork of
[Alacritty](https://github.com/alacritty/alacritty) that tracks its `master`
branch, so it shares Alacritty's design: by integrating with other
applications, rather than reimplementing their functionality, it manages to
provide a flexible set of [features](./docs/features.md) with high performance.
The supported platforms currently consist of BSD, Linux, macOS and Windows;
vivacitty itself is mainly used and tested on Windows.

Like Alacritty, the software is considered to be at a **beta** level of
readiness.

Differences from Alacritty:

- `terminal.cell_widths`: override the number of cells occupied by specific
  characters, e.g. to draw `①②③` two cells wide without overlapping the next
  character. See [Configuration](#configuration).
- The names below are changed so that vivacitty can be installed and run next
  to Alacritty. Everything else keeps the upstream name, including
  `TERM=alacritty`, the other `ALACRITTY_*` variables, the manual pages and the
  crate names.

| | Alacritty | vivacitty |
|---|---|---|
| Executable | `alacritty` | `vivacitty` |
| Config file | `alacritty/alacritty.toml` | `vivacitty/vivacitty.toml` (see [Configuration](#configuration)) |
| Window title and class | `Alacritty` | `vivacitty` |
| IPC variables | `ALACRITTY_SOCKET`, `ALACRITTY_WINDOW_ID` | `VIVACITTY_SOCKET`, `VIVACITTY_WINDOW_ID` |
| Icon | Alacritty logo | modified Alacritty logo with a low-poly V |

## Features

vivacitty has the same features as Alacritty, plus `terminal.cell_widths`. You
can find an overview over Alacritty's features [here](./docs/features.md).

## Further information

Articles about Alacritty, which vivacitty is based on:

- [Announcing Alacritty, a GPU-Accelerated Terminal Emulator](https://jwilm.io/blog/announcing-alacritty/) January 6, 2017
- [A talk about Alacritty at the Rust Meetup January 2017](https://www.youtube.com/watch?v=qHOdYO3WUTk) January 19, 2017
- [Alacritty Lands Scrollback, Publishes Benchmarks](https://jwilm.io/blog/alacritty-lands-scrollback/) September 17, 2018

## Installation

There are no package manager entries or prebuilt binaries for vivacitty yet.
Build it from source following Alacritty's [INSTALL.md](INSTALL.md); the
resulting executable is `target/release/vivacitty` (`vivacitty.exe` on
Windows).

On Windows, positioning around characters overridden by `cell_widths` relies
on a recent ConPTY: place `conpty.dll` and `OpenConsole.exe` from Microsoft's
[`Microsoft.Windows.Console.ConPTY`](https://www.nuget.org/packages/Microsoft.Windows.Console.ConPTY)
package next to the executable. The ConPTY shipped with Windows rewrites
cursor movement based on its own character widths.

### Requirements

- At least OpenGL ES 2.0
- [Windows] ConPTY support (Windows 10 version 1809 or higher)

## Configuration

vivacitty uses Alacritty's configuration format. You can find the
documentation in `man 5 alacritty`, or by looking at [the website] if you do
not have the manpages installed. `terminal.cell_widths` is documented in
[`extra/man/alacritty.5.scd`](extra/man/alacritty.5.scd); it is not on the
website.

[the website]: https://alacritty.org/config-alacritty.html

vivacitty doesn't create the config file for you, but it looks for one in the
following locations:

1. `$XDG_CONFIG_HOME/vivacitty/vivacitty.toml`
2. `$XDG_CONFIG_HOME/vivacitty.toml`
3. `$HOME/.config/vivacitty/vivacitty.toml`
4. `$HOME/.vivacitty.toml`
5. `/etc/vivacitty/vivacitty.toml`

On Windows, the config file will be looked for in:

* `%APPDATA%\vivacitty\vivacitty.toml`

vivacitty does not read the Alacritty config. To reuse it, copy it to one of
the locations above.

## Contributing

vivacitty is a personal fork. Issues specific to vivacitty, such as
`cell_widths`, belong to this repository; everything else is better reported
to [Alacritty](https://github.com/alacritty/alacritty), following its
[`CONTRIBUTING.md`](CONTRIBUTING.md).

## FAQ

**_Is it really the fastest terminal emulator?_**

vivacitty shares Alacritty's terminal core and renderer. Benchmarking terminal
emulators is complicated. Alacritty uses
[vtebench](https://github.com/alacritty/vtebench) to quantify terminal emulator
throughput and manages to consistently score better than the competition using
it.

Other aspects like latency or framerate and frame consistency are more difficult
to quantify. Some terminal emulators also intentionally slow down to save
resources, which might be preferred by some users.

If you have doubts about the performance or usability, the best way to
quantify terminal emulators is always to test them with **your** specific
usecases.

**_Why isn't feature X implemented?_**

vivacitty follows Alacritty here: it has many great features, but not every
feature from every other terminal. You won't find things like tabs or splits
(which are best left to a window manager or [terminal multiplexer][tmux]) nor
niceties like a GUI config editor.

[tmux]: https://github.com/tmux/tmux

## License

vivacitty is released under the [Apache License, Version 2.0], like
Alacritty, whose copyright notices are kept. The icon is a modified version
of the Alacritty logo, under the same license.

[Apache License, Version 2.0]: LICENSE-APACHE
