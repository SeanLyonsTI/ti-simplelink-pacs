# CC27xxx10 Tests

This directory contains a blinky example to exercise the PAC.
The `cc27xxx10` devices aren't supported in probe-rs yet so openocd is used from [TI's openocd fork](https://github.com/TexasInstruments/ti-openocd).
Last tested revision is `ti-v1.1.1`

## Debug

`openocd` from the fork above needs to be cloned and on path. You will have to build it using the openocd readme.

Then, the blinky application can be flashed using `cargo run`.