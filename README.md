<div align="center">

# MelonRS

[![CI](https://github.com/MelonRS/MelonRS/actions/workflows/rust.yml/badge.svg)](https://github.com/MelonRS/MelonRS/actions/workflows/rust.yml)
[![License: GPL](https://img.shields.io/badge/License-GPLv3-yellow.svg)](https://opensource.org/licenses/gpl-3-0)

</div>

MelonRS (Melon Rust) is a Minecraft server written in Rust, forked from Pumpkin. It is built for servers that need to run the same world for a long time, such as large anarchy servers, with a focus on performance, stability, and plugin support.

## Goals

- **Long-running worlds**: built for servers that stay up on the same world for months or years.
- **Performance**: uses multi-threading and Rust for efficient tick and world handling.
- **Plugin support**: native and Wasm plugin APIs for extending the server.
- **Compatibility**: targets vanilla Java Edition mechanics where practical.

## Quick Start

Build from source:

```sh
cargo build --release -p melon
```

The release binary is `target/release/melon` (`melon.exe` on Windows).

Run it from the directory where you want server files to be created:

```sh
./target/release/melon
```

## Features

- Java Edition server implementation in Rust
- World loading, saving, lighting, and chunk generation
- Plugin system (native and Wasm)
- Configuration via TOML
- Commands, permissions, inventories, chat, and entities (work in progress)

## Contributing

Contributions are welcome. See [CONTRIBUTING.md](CONTRIBUTING.md).

## License & Attribution

* **MelonRS Server**: Licensed under the [GNU General Public License v3.0 (GPLv3)](LICENSE).
* **Plugin API (`melon-plugin-api` & `melon-plugin-wit`)**: Dual-licensed under [MIT](crates/melon-plugin-api/LICENSE-MIT) OR [Apache-2.0](crates/melon-plugin-api/LICENSE-APACHE).
* **Third-Party Assets & Data**: Bedrock mappings, protocol conversion data, and Minecraft assets are subject to their respective licenses and attribution terms. See [assets/NOTICE.md](assets/NOTICE.md) for full details.
