#![no_std]
#![no_main]

use cc27xxx10_pac as cc27xxx10;
use cc27xxx10_pac::ccfg::Ccfg;
use cc27xxx10_pac::scfg::Scfg;
use cortex_m_rt::entry;

// pick a panicking behavior
use panic_halt as _; // you can put a breakpoint on `rust_begin_unwind` to catch panics
                     // use panic_abort as _; // requires nightly
                     // use panic_itm as _; // logs messages over ITM; requires ITM support
                     // use panic_semihosting as _; // logs messages to the host stderr; requires a debugger
use rtt_target::rtt_init_defmt;

// CCFG configuration - Customer Configuration
#[used]
#[no_mangle]
#[link_section = ".ccfg"]
pub static CCFG: Ccfg = Ccfg::new().update_crcs();

// SCFG configuration - Security Configuration (specific to cc27xxx10)
#[used]
#[no_mangle]
#[link_section = ".scfg"]
pub static SCFG: Scfg = Scfg::new().update_crcs();

#[entry]
fn main() -> ! {
    rtt_init_defmt!();
    defmt::println!("Init CC27xxx10");
    let p = cc27xxx10::Peripherals::take().unwrap();
    p.gpio.doe15_12().write(|w| w.dio12().set_bit());

    loop {
        p.gpio.douttgl15_12().write(|w| w.dio12().set_bit());
        cortex_m::asm::delay(48_000_000);
        defmt::println!("Hello from CC27xxx10!");
    }
}
