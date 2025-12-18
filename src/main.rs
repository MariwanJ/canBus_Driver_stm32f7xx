#![no_main]
#![no_std]
#![allow(non_snake_case)]

/**
 *          CAN Template - not fully tested, but works for normal operation as per this example
 *
 */
use fugit::HertzU32;
use panic_halt as _;

#[cfg(debug_assertions)] //To allow having the hprintln in debug, but not in release
use cortex_m_semihosting::{ hprintln };

use stm32f7xx_hal::{
    gpio::GpioExt,
    pac::{ self },
    rcc::{ HSEClock, HSEClockMode, RccExt, PLLP },
    rtc::{ Rtc, RtcClock },
};
mod timers;
use timers::Ticker;
use cortex_m_rt::entry;

mod can_mod;
mod can_mod_h;
use can_mod_h::*;

#[entry]
fn main() -> ! {
    let mut dp = pac::Peripherals::take().unwrap();

    //RCC->AHB1ENR |= (1 << 3); // Enable GPIOD clock
    dp.RCC.ahb1enr.modify(|r, w| unsafe { w.bits(r.bits() | (1 << 3)) }); // enable GPIODEN (bit 3)

    // Initialize the system clock
    let rcc_regs = unsafe { &*pac::RCC::ptr() };

    let mut rcc = dp.RCC.constrain();
    // Configure the clock based on STM32IDECubeMX
    let clocks = rcc.cfgr
        .hse(HSEClock::new(HertzU32::MHz(8), HSEClockMode::Oscillator)) //  // Assuming an 8 MHz HSE crystal
        .sysclk(HertzU32::MHz(216)) // Set system clock to 216 MHz
        .use_pll()
        .pllq(9) // Set PLLQ
        .plln(216)
        .pclk1(HertzU32::MHz(54)) // ← THIS sets APB1 = /4
        .pllp(PLLP::Div2)
        .pllm(4)
        .freeze();

    // Enable clock
    rcc_regs.apb1enr.modify(|r, w| unsafe { w.bits(r.bits() | (1 << 25)) }); // CAN1EN
    //dp.RCC.apb1enr.modify(|r, w| unsafe { w.bits(r.bits() | (1 << 26)) }); // CAN2EN
    rcc_regs.apb1enr.modify(|r, w| unsafe { w.bits(r.bits() | (1 << 13)) }); // CAN3EN (correct bit field)

    // Reset CAN via RCC
    //can1
    rcc_regs.apb1rstr.modify(|r, w| unsafe { w.bits(r.bits() | (1 << 25)) });
    rcc_regs.apb1rstr.modify(|r, w| unsafe { w.bits(r.bits() & !(1 << 25)) });

    //can2
    //dp.RCC.apb1rstr.modify(|r, w| unsafe { w.bits(r.bits() | (1 << 26)) });
    //dp.RCC.apb1rstr.modify(|r, w| unsafe { w.bits(r.bits() & !(1 << 26)) });

    //can3
    rcc_regs.apb1rstr.modify(|r, w| unsafe { w.bits(r.bits() | (1 << 13)) });
    rcc_regs.apb1rstr.modify(|r, w| unsafe { w.bits(r.bits() & !(1 << 13)) });

    let gpiob = dp.GPIOB.split(); //LED digital out
    let gpioc = dp.GPIOC.split(); // Button Digital in
    let gpiod = dp.GPIOD.split(); // UART2
    let mut led1 = gpiob.pb0.into_push_pull_output();
    // Create mutable references to APB1 and PWR

    // Create a new RTC instance
    let my_rtc = Rtc::new(
        dp.RTC,
        7999,
        127,
        RtcClock::Hse { divider: 8 },
        clocks,
        &mut rcc.apb1,
        &mut dp.PWR
    ).expect("RTC initialization failed");

    let mut ticker = Ticker::new(my_rtc);
    let mut mytimer = MyTimer::new_default(&mut ticker);

    let canTD1 = gpiob.pb9.into_alternate::<AF9>().set_speed(stm32f7xx_hal::gpio::Speed::VeryHigh);
    let canRD1 = gpiob.pb8.into_alternate::<AF9>().set_speed(stm32f7xx_hal::gpio::Speed::VeryHigh);

    let canTD3 = gpiob.pb4.into_alternate::<AF11>().set_speed(stm32f7xx_hal::gpio::Speed::VeryHigh);
    let canRD3 = gpiob.pb3.into_alternate::<AF11>().set_speed(stm32f7xx_hal::gpio::Speed::VeryHigh);

    let pins1 = CanPins { td: canTD1, rd: canRD1 };
    let pins3 = CanPins { td: canTD3, rd: canRD3 };

    let mut can1: CanStruct<_, _, _> = Constructor::new(dp.CAN1, pins1);
    let mut can2: CanStruct<_, _, _> = Constructor::new(dp.CAN3, pins3);

    let can_add1 = 0x100;
    let can_add2 = 0x100;
    let data: [u8; 8] = [10, 20, 30, 40, 50, 60, 70, 80];
    let mut buffer: [u8; 8] = [0, 0, 0, 0, 0, 0, 0, 0];
    let size1: usize = 8;

    can1.can_master_reset();
    can2.can_master_reset();

    can1.can_mode(CanMode::Normal);
    can2.can_mode(CanMode::Normal);

    if can1.is_normal_mode() {
        #[cfg(debug_assertions)] //To allow having the hprintln in debug, but not in release
        hprintln!("is normal mode can1"); // Print message
    }
    if can2.is_normal_mode() {
        #[cfg(debug_assertions)] //To allow having the hprintln in debug, but not in release
        hprintln!("is normal mode can2"); // Print message
    }

    loop {
        led1.set_low();

        mytimer.blocking_is_ready();

        #[cfg(debug_assertions)] //To allow having the hprintln in debug, but not in release
        hprintln!("Toggled PC13"); // Print message

        match can1.read(can_add2, &mut buffer, size1) {
            Ok(_) => {
                #[cfg(debug_assertions)] //To allow having the hprintln in debug, but not in release
                hprintln!("{:?}", buffer);
            }
            Err(e) => {
                #[cfg(debug_assertions)] //To allow having the hprintln in debug, but not in release
                hprintln!("Error {:?}", e);
            }
        }

        led1.set_high();

        mytimer.blocking_is_ready();

        match can2.write(can_add1, &data) {
            Ok(_) => {
                hprintln!("Data sent");
            }
            Err(CanError::MailboxBusy) => {
                hprintln!("Mailbox busy !!!");
            }
            Err(e) => {
                hprintln!("CAN error: {:?}", e);
            }
        }
    }
}

/* Needed to be able to compile for this processor */
use critical_section::{ self, acquire };
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _critical_section_1_0_acquire() {
    acquire();
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _critical_section_1_0_release() {
    // No action needed; just return.
}
use crate::{ can_mod_h::AF9, pac::interrupt, timers::{ baseT, MyTimer } };
#[interrupt]
fn QUADSPI() {
    // dummy QUADSPI interrupt handler or you get link error, must be a BUG!!!
}
