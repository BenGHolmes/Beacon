//! Blinks the LED on a Pico board
//!
//! This will blink an LED attached to GP25, which is the pin the Pico uses for the on-board LED.
#![no_std]
#![no_main]

mod board;

use bsp::entry;
use defmt::*;
use defmt_rtt as _;
use panic_probe as _;

use rp_pico as bsp;

use board::Board;

#[entry]
fn main() -> ! {
    info!("Program start");

    let mut board = Board::init();

    loop {
        info!("on!");
        board.carrier.on();
        board.delay.delay_ms(100);

        info!("off");
        board.carrier.off();
        board.delay.delay_ms(900);

        board.watchdog.feed();
    }
}
