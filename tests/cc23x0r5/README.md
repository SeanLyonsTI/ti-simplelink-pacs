# PAC Blinky

This is an example binary for the cc23x0r5 PAC. It blinks the green LED
(DIO15) on the LaunchPad.
This is done to ensure that the PAC is working correctly.
It is based on the [cortex-m template](https://github.com/rust-embedded/cortex-m-quickstart).

This test is not meant to be extensive, but is a good benchmark to see if the
PAC is functioning correctly because it checks:

1. Interrupt Vectors are provided
1. GPIO can be driven

## Debug

Probe-rs is needed for flashing the device and also running the tests.
`cargo xtask install-deps` installs the right version.

Run it with `cargo embed`.

## Testing

There are a couple of tests written using
[Embedded-test](https://crates.io/crates/embedded-test).

This means that `cargo test` will execute these tests.
Testing is kept limited to only check that the PAC is working.
