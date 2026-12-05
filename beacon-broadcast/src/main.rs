//! Blinks the LED on a Pico board
//!
//! This will blink an LED attached to GP25, which is the pin the Pico uses for the on-board LED.
#![no_std]
#![no_main]

use bsp::entry;
use cortex_m::delay::Delay;
use defmt::*;
use defmt_rtt as _;
use embedded_hal::pwm::SetDutyCycle;
use panic_probe as _;

use rp_pico::{self as bsp, hal::gpio::bank0::Gpio9};

use bsp::hal::{
    clocks::Clock,
    clocks::ClocksManager,
    fugit::{ExtU32, HertzU32, RateExtU32},
    gpio::{bank0::Gpio25, FunctionNull, Pin, PullDown},
    pac,
    pll::{common_configs::PLL_USB_48MHZ, setup_pll_blocking, PLLConfig},
    pwm::{FreeRunning, Pwm4, Slice},
    watchdog::Watchdog,
    xosc::setup_xosc_blocking,
};

/// 12 MHz ÷ 2 = 6 MHz reference × 147 = 882 MHz VCO, ÷ 5 ÷ 2 = 88.2 MHz system clock.
/// (Post-divider 7 would give a closer match, but rp2040-hal rejects it: it allows 1–6.)
const BEACON_PLL: PLLConfig = PLLConfig {
    vco_freq: HertzU32::MHz(882),
    refdiv: 2,
    post_div1: 5,
    post_div2: 2,
};

/// 193 counts per period: 88.2 MHz ÷ 193 = 456,994.82 Hz.
const PWM_TOP: u16 = 192;

pub struct Carrier {
    pwm: Slice<Pwm4, FreeRunning>,
}

impl Carrier {
    pub fn new(
        mut pwm: Slice<Pwm4, FreeRunning>,
        led_pin: Pin<Gpio25, FunctionNull, PullDown>,
        probe_pin: Pin<Gpio9, FunctionNull, PullDown>,
    ) -> Self {
        pwm.set_div_int(1);
        pwm.set_top(PWM_TOP);
        pwm.channel_b.output_to(led_pin);
        pwm.channel_b.output_to(probe_pin);

        let mut carrier = Carrier { pwm };
        carrier.off(); // Set to known state before enabling
        carrier.pwm.enable();

        carrier
    }

    pub fn on(&mut self) {
        let Ok(()) = self.pwm.channel_b.set_duty_cycle_fraction(1, 2);
    }

    pub fn off(&mut self) {
        let Ok(()) = self.pwm.channel_b.set_duty_cycle_fully_off();
    }
}

pub struct Board {
    pub delay: Delay,
    pub carrier: Carrier,
    pub watchdog: Watchdog,
}

impl Board {
    pub fn init() -> Self {
        let mut pac = pac::Peripherals::take().unwrap();
        let core = pac::CorePeripherals::take().unwrap();
        let mut watchdog = Watchdog::new(pac.WATCHDOG);

        /*
         * Copy setup of init_clocks_and_plls but with my own timing
         *
         *  Reference divider	    2 (6 MHz reference)
         *  PLL feedback divider    209 (internal oscillator at 1254 MHz)
         *  Post dividers	        7 and 2
         *  System clock	        89.5714 MHz
         *  Divide by 196	        456,997.08 Hz (−2.9 Hz)
         */
        let xosc = setup_xosc_blocking(pac.XOSC, bsp::XOSC_CRYSTAL_FREQ.Hz()).unwrap();

        // Configure watchdog tick generation to tick over every microsecond
        watchdog.enable_tick_generation((bsp::XOSC_CRYSTAL_FREQ / 1_000_000) as u8);

        let mut clocks = ClocksManager::new(pac.CLOCKS);

        let pll_sys = setup_pll_blocking(
            pac.PLL_SYS,
            xosc.operating_frequency(),
            BEACON_PLL,
            &mut clocks,
            &mut pac.RESETS,
        )
        .unwrap();

        let pll_usb = setup_pll_blocking(
            pac.PLL_USB,
            xosc.operating_frequency(),
            PLL_USB_48MHZ,
            &mut clocks,
            &mut pac.RESETS,
        )
        .unwrap();

        clocks.init_default(&xosc, &pll_sys, &pll_usb).unwrap();

        let delay = cortex_m::delay::Delay::new(core.SYST, clocks.system_clock.freq().to_Hz());

        // PWM setup
        let sio = bsp::hal::Sio::new(pac.SIO);
        let pins = bsp::Pins::new(
            pac.IO_BANK0,
            pac.PADS_BANK0,
            sio.gpio_bank0,
            &mut pac.RESETS,
        );
        let slices = bsp::hal::pwm::Slices::new(pac.PWM, &mut pac.RESETS);

        let carrier = Carrier::new(slices.pwm4, pins.led, pins.gpio9);

        // Reset the chip if the main loop ever stops feeding the watchdog, so a hang can't leave the carrier stuck on.
        watchdog.pause_on_debug(true);
        watchdog.start(1_500.millis());

        Self {
            delay,
            carrier,
            watchdog,
        }
    }
}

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
