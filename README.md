# bracket

Pretty screenshots of code, from the terminal. Opinionated on purpose: Dracula syntax colors, a macOS-style window, warm stone gray all around.

| Dark (Dracula) | Light (Alucard) |
| --- | --- |
| ![dark](docs/dark.png) | ![light](docs/light.png) |

## Use

```sh
cargo build --release

# render a file to PNG
./target/release/bracket examples/sample.rs -o out.png
./target/release/bracket examples/sample.rs -l -o out.png   # light

# or pipe it in
pbpaste | ./target/release/bracket - --lang rs -o out.png
```

Flags: `-l/--light`, `--lang`, `-t/--title`, `--scale` (default 2), `--padding` (default 80), `-o/--output`.

## Live preview (gpui)

`bracket-ui` shows the same render in a window. It uses [gpui](https://crates.io/crates/gpui), so it needs Xcode's Metal toolchain (`xcodebuild -downloadComponent MetalToolchain`).

```sh
cargo run --release --features gui --bin bracket-ui -- examples/sample.rs
```

Keys: `t` toggle dark/light, `c` copy PNG, `s` save to `~/Desktop`, `r` reload.

Known issue: gpui text doesn't paint on my machine, so the app has no on-screen text. The preview and keys work.

## Notes

- Syntax highlighting uses syntect's bundled grammars (no TypeScript or TOML yet).
- Bundled font: [JetBrains Mono](https://github.com/JetBrains/JetBrainsMono), SIL OFL 1.1.
- Licensed under MIT (see `LICENSE`).
