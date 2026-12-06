<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://www.ti.com/content/dam/ticom/images/identities/ti-brand/ti-logo-hz-1c-white.svg" width="300">
  <img alt="Texas Instruments Logo" src="https://www.ti.com/content/dam/ticom/images/identities/ti-brand/ti-hz-2c-pos-rgb.svg" width="300">
</picture>

# TI SimpleLink PACs

This repository contains TI's `TI SimpleLink PACs` Software Development Kit (SDK).

[Summary](#summary) | [Setup Instructions](#setup-instructions) | [Build Instructions](#build-instructions) | [Supported Devices](#supported-devices) | [Licensing](#licensing) | [Contributions](#contributions) | [How It Works](#how-it-works) | [Developer Resources](#developer-resources)
</div>

## Summary

This repository contains Peripheral Access Crates (PACs) for TI's SimpleLink
series of microcontrollers. These provide a register access layer to the device
for use with the Rust programming language.

All these crates are automatically generated using [svd2rust].

## Supported Devices

Every device family within the chip series has its own PAC.
A device family is how TI groups similar devices that share the same peripherals.
In this naming scheme `x` is a wildcard.

To prevent lots of repetition in the crates, there is one PAC per device family,
not per device.

The PACs are listed below:

| PAC                 | Supported Devices                                                                      | TI SDK Link                                                                        | target                       |
|---------------------|----------------------------------------------------------------------------------------|------------------------------------------------------------------------------------|------------------------------|
| `cc23x0r5`          | CC23x0R5 family                                                                        | https://github.com/TexasInstruments/simplelink-lowpower-f3-sdk                     | `thumbv6m-none-eabi`         |
| `cc27xxx10`         | CC27xxx10 family                                                                       | https://github.com/TexasInstruments/simplelink-lowpower-f3-sdk                     | `thumbv8m.main-none-eabihf`  |

## Setup Instructions

### Installing Dependencies

In order to generate the PACs you will need some dependencies to be installed
and on your PATH. Install them by running the following:

Install `rustup` (Rust's toolchain manager) from
[Rust's Install Webpage](https://rust-lang.org/tools/install/).

The Rust version and the targets are pinned in `rust-toolchain.toml`.
`rustup` installs them the first time you run `cargo` in this repo:

```bash
cargo --version
```

Install other Rust deps using Cargo:

```bash
cargo xtask install-deps
```

This installs svd2rust and form, which generate the PACs, and probe-rs, which
flashes and tests the examples, each at the version this repo needs.

### Updating PACs

Note: This section is only needed if you want to regenerate the PAC and SVD file.

1. Update the SVD files in the `svds` folder
1. Update or add the xcfg info as needed in `input` folder
1. Run `cargo xtask generate`

## Build Instructions

To build a PAC:

```bash
cd pacs/cc23x0r5
cargo build --target thumbv6m-none-eabi
```

```bash
cd pacs/cc27xxx10
cargo build --target thumbv8m.main-none-eabihf
```

To build and run the blinky example:

```bash
cd tests/cc23x0r5
cargo build
cargo embed
```

```bash
cd tests/cc27xxx10
cargo build
cargo embed
```

To run the tests:

```bash
cd tests/cc23x0r5
cargo test
```

## Licensing

See the [License](LICENSE.txt).

## Contributions

This repository is not currently accepting community contributions.

## How it works

This repo tries to automate as much as possible using [svd2rust].
This section seeks to describe how this repo is built.

To see how the code is organized, try running the command below

```
$ tree -L 2
```
This should give an output similar to below:

```txt
.
├── Cargo.lock
├── Cargo.toml
├── LICENSE.txt
├── README.md
├── input
│   └── devices
├── pacs
│   ├── cc23x0r5
│   └── cc27xxx10
├── svds
│   ├── cc23x0r5.svd
│   └── cc27xxx10.svd
├── tests
│   ├── cc23x0r5
│   └── cc27xxx10
├── tools
│   └── generate_pacs.py
└── xtask
    ├── Cargo.toml
    └── src
```

The creation of pacs from the input SVD files is automated using
`tools/generate_pacs.py`.

### Input files

The `input` directory contains Rust files that cannot be generated via [svd2rust].
In general, we try to automate as much as possible and use the SVD file as
a single source of truth. However, certain things such as xCFG must be
hand maintained. Anything handmaintained should be kept in `input`.

---

## Developer Resources

[TI E2E™ design support forums](https://e2e.ti.com) | [Learn about software development at TI](https://www.ti.com/design-development/software-development.html) | [Training Academies](https://www.ti.com/design-development/ti-developer-zone.html#ti-developer-zone-tab-1) | [TI Developer Zone](https://dev.ti.com/)

[svd2rust]: https://github.com/rust-embedded/svd2rust