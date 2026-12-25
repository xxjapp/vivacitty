<p align="center">
    <img width="200" alt="vivacitty Logo" src="extra/logo/vivacitty-term.svg">
</p>

<h1 align="center">vivacitty - A fast, cross-platform, OpenGL terminal emulator</h1>

<p align="center">
  <img alt="vivacitty - A fast, cross-platform, OpenGL terminal emulator"
       src="extra/promo/vivacitty-readme.png">
</p>

## About

vivacitty is a modern terminal emulator that comes with sensible defaults, but
allows for extensive [configuration](#configuration). By integrating with other
applications, rather than reimplementing their functionality, it manages to
provide a flexible set of [features](./docs/features.md) with high performance.
The supported platforms currently consist of BSD, Linux, macOS and Windows.

vivacitty is a fork of [Alacritty](https://github.com/alacritty/alacritty) and
tracks its `master` branch. It can be installed next to Alacritty.

The software is considered to be at a **beta** level of readiness.

## Features

You can find an overview over the features available in vivacitty
[here](./docs/features.md). In addition, `terminal.cell_widths` overrides the
number of cells occupied by specific characters, e.g. to draw `①②③` two cells
wide without overlapping the next character.

## Installation

There are no prebuilt binaries yet. Install the Rust compiler and the
[dependencies](INSTALL.md#dependencies) for your platform, then build
vivacitty from this repository:

```sh
git clone https://github.com/xxjapp/vivacitty.git
cd vivacitty
cargo build --release --locked
```

The executable is `target/release/vivacitty` (`target\release\vivacitty.exe`
on Windows); copy it to a directory of your choice.

The rest of [INSTALL.md](INSTALL.md) is written for Alacritty:
`cargo install alacritty`, the desktop entry, the manual page and the shell
completions there install Alacritty's files and would replace those of an
Alacritty installed side by side. The [terminfo](INSTALL.md#terminfo) step
still applies, since vivacitty uses `TERM=alacritty`. Shell completions for
vivacitty are in [`extra/completions`](extra/completions).

On Windows, positioning around characters overridden by `cell_widths` relies
on a recent ConPTY: place `conpty.dll` and `OpenConsole.exe` from Microsoft's
[`Microsoft.Windows.Console.ConPTY`](https://www.nuget.org/packages/Microsoft.Windows.Console.ConPTY)
package next to the executable. The ConPTY shipped with Windows rewrites
cursor movement based on its own character widths.

### Requirements

- At least OpenGL ES 2.0
- [Windows] ConPTY support (Windows 10 version 1809 or higher)

## Configuration

You can find the documentation for the configuration in `man 5 alacritty`, or
by looking at [the website] if you do not have the manpages installed.
`terminal.cell_widths` is documented only in
[`extra/man/alacritty.5.scd`](extra/man/alacritty.5.scd).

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

## Contributing

Issues and pull requests are welcome. A guideline about contributing can be
found in the [`CONTRIBUTING.md`](CONTRIBUTING.md) file.

## FAQ

**_Is it really the fastest terminal emulator?_**

Benchmarking terminal emulators is complicated. The terminal core and renderer
are measured with [vtebench](https://github.com/alacritty/vtebench), which
quantifies terminal emulator throughput.

Other aspects like latency or framerate and frame consistency are more difficult
to quantify. Some terminal emulators also intentionally slow down to save
resources, which might be preferred by some users.

If you have doubts about vivacitty's performance or usability, the best way to
quantify terminal emulators is always to test them with **your** specific
usecases.

## License

vivacitty is released under the [Apache License, Version 2.0].

[Apache License, Version 2.0]: LICENSE-APACHE
