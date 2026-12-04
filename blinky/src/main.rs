//! Blinks the LED on a Pico board
//!
//! This will blink an LED attached to GP25, which is the pin the Pico uses for the on-board LED.
#![no_std]
#![no_main]

use bsp::entry;
use defmt::*;
use defmt_rtt as _;
use embedded_hal::digital::OutputPin;
use panic_probe as _;

// Provide an alias for our BSP (Board Support Package) so we can switch targets quickly.
// Uncomment the BSP you included in Cargo.toml, the rest of the code does not need to change.
use rp_pico as bsp;
// use sparkfun_pro_micro_rp2040 as bsp;

use bsp::hal::{
    clocks::{init_clocks_and_plls, Clock},
    pac,
    sio::Sio,
    watchdog::Watchdog,
};

#[entry]
fn main() -> ! {
    info!("Program start");
    
    // pac is Peripheral Access Crate. Give our program ownership of all hardware
    let mut pac = pac::Peripherals::take().unwrap();
   
    // core is stuff for the actual chip. pac includes things specific to the 2040
    let core = pac::CorePeripherals::take().unwrap();
    
    // Watchdog resets the chip if it isn't "fed" before the time runs out. The timer
    // is never started in this code, so it's not really used. But this is useful in industry.
    // Here it's required because the 2040 has the tick generator inside the watchdog peripheral
    let mut watchdog = Watchdog::new(pac.WATCHDOG);
    
    // SIO is single-cycle I/O bank
    let sio = Sio::new(pac.SIO);

    // Switches clock over to the more accurate 12MHz crystal
    let clocks = init_clocks_and_plls(
        bsp::XOSC_CRYSTAL_FREQ, // External high-speed crystal on the pico board is 12Mhz
        pac.XOSC,               // External oscillator 
        pac.CLOCKS,             // Clock generator block
        pac.PLL_SYS,            // System clock phase locked loop
        pac.PLL_USB,            // USB clock phase locked loop
        &mut pac.RESETS,
        &mut watchdog,
    )          // Result<ClocksManager, InitError>
    .ok()      // Option<ClocksManager>: Ok(x) → Some(x), Err(_) → None
    .unwrap(); // ClocksManager, or panic if None


    let mut delay = cortex_m::delay::Delay::new(core.SYST, clocks.system_clock.freq().to_Hz());

    // Pins::new takes 3 GPIO inputs. Controlling a single pin on the RP2040 involves three separate hardware blocks
    //   - IO_BANK0:   chooses the pin's function, meaning which peripheral drives it: 
    //                 SIO (plain GPIO), UART, SPI, PWM, PIO and so on. It also handles pin interrupts.
    //
    //   - PADS_BANK0: the pin's electrical settings: pull-up and pull-down resistors, drive strength, slew rate, input enable.
    //
    //   - SIO:        the actual logic levels when the pin is used as plain GPIO: set high, set low, read input.
    let pins = bsp::Pins::new(
        pac.IO_BANK0,
        pac.PADS_BANK0,
        sio.gpio_bank0,
        &mut pac.RESETS,
    );

     
    let mut led_pin = pins.led.into_push_pull_output();

    loop {
        info!("on!");
        led_pin.set_high().unwrap();
        delay.delay_ms(500);
        info!("off!");
        led_pin.set_low().unwrap();
        delay.delay_ms(500);
    }
}

// End of file
