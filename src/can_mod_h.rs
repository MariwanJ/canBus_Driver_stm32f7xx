#![no_std]
#![allow(non_snake_case)]

//! # Controller Area Network (CAN) Interface
//!
//! ## Alternate function remapping
//!
//!         AF9
//! TX: Alternate Push-Pull Output
//! RX: Input
//!
//! ### CAN1  AF9
//!
//! | Function |         |         |       |
//! |----------|---------|---------|-------|
//! | TX       | PD1     | PA12    | PB9   |
//! | RX       | PD0     | PA11    | PB8   |
//!
//!
//! ### CAN2   AF9
//!
//! | Function |         |       |
//! |----------|---------|-------|
//! | TX       | PB6     | PB13  |
//! | RX       | PB5     | PB12  |
//!
//!
//! ### CAN3  AF11
//!
//! | Function |         |       |
//! |----------|---------|-------|
//! | TX       | PB4     | PA15  |
//! | RX       | PB3     | PA8   |
//!
//!
//! Tabel 13 - page 90 Datasheet (not the Ref manual)
use embedded_hal::blocking::can;
use cortex_m::Peripherals;
use stm32f7::stm32f767::rcc::APB1ENR;
use stm32f7xx_hal::pac::RCC;
use stm32f7xx_hal::rcc::APB1;


use core::str::Bytes;

use stm32f7::stm32f767::CAN1;
use stm32f7xx_hal::gpio::{ PD1, PD0, PA12, PA11, PB9, PB8 }; //CAN1
use stm32f7xx_hal::gpio::{ PB6, PB5, PB13, PB12 }; //CAN2
use stm32f7xx_hal::gpio::{ PB4, PB3, PA15, PA8 }; //CAN3
use stm32f7xx_hal::{ pac };

pub const AF11: u8 = 11;
pub const AF9: u8 = 9;

#[derive(Debug, Clone, Copy)]
pub struct CanPins<TD, RD> {
    pub td: TD, //AF9 for can1,2 and AF11 for can3
    pub rd: RD, //SHOULD BE ALSO the same as above
}
// // CAN1 / CAN2 use AF9
// pub type Can1Set1 = CanPins<AF9, PD1, PD0>; //AF9
// pub type Can1Set2 = CanPins<AF9, PA12, PA11>;
// pub type Can1Set3 = CanPins<AF9, PB9, PB8>;

// // CAN2 (AF9 as well)
// pub type Can2Set1 = CanPins<AF9, PB6, PB5>; //AF9
// pub type Can2Set2 = CanPins<AF9, PB13, PB12>;

// // CAN3 uses AF11
// pub type Can3Set1 = CanPins<AF11, PB4, PB3>; //AF11
// pub type Can3Set2 = CanPins<AF11, PA15, PA8>;
// pub enum Can1PinsUnion {
//     Can1Set1(Can1Set1),
//     Can1Set2(Can1Set2),
//     Can1Set3(Can1Set3),

//     Can2Set1(Can2Set1),
//     Can2Set2(Can2Set2),

//     Can3Set1(Can3Set1),
//     Can3Set2(Can3Set2),
// }
// Marker trait to implement generic CAN instances

#[derive(Debug, Clone, Copy)]
pub enum CanError {
    MailboxBusy,
    PayloadTooLarge,
    InvalidId,
    TransmissionError,
    ArbitrationLost,
    BusOff,
    BufferTooSmall,
    NoMessage,
    IdMismatch,
    Stuff_001,
    Form_010,
    Acknowledgment_011,
    Bit_100,
    Bit_101,
    CRC_110,
    Set_111,
}
pub enum CanMode {
    Normal,
    Sleep,
    TestSilent,
    TestLoopback,
    TestLoopbackSilent,
}

pub trait CanInstance {}

impl CanInstance for pac::CAN1 {}
impl CanInstance for pac::CAN2 {}
impl CanInstance for pac::CAN3 {}

#[derive(Debug, Clone, Copy)]
pub struct FILTER {
    pub bank: u8,
    pub bank_min: u8,
    pub bank_max: u8,
}

#[derive(Debug, Clone)] // CAN wrapper struct
pub struct CanStruct<U: CanInstance, T, R> {
    pub can: U,
    pub pins: CanPins<T, R>,
    pub filter_bank: FILTER,
}

pub trait Constructor<U, T, R> {
    fn new(can_instance: U, pins: CanPins<T, R>) -> Self;
    fn can_init(&mut self, val: bool);
    fn can_master_reset(&mut self);
    fn transmission_ok(&mut self, ch: u8) -> bool; // Changed to &self since we're just checking
    fn fifo_over_run(&mut self, ch: usize) -> bool; // Changed to &self
    fn use_can32bit_scale(&mut self, val: bool);
    fn transmission_err(&mut self, ch: u8) -> bool; // Changed to &self
    fn enable_err_interrupt(&mut self, val: bool);
    fn enable_fifo_pending_interrupt(&mut self, ch: u8, val: bool);
    fn reset_last_error(&mut self);
    fn get_last_error(&mut self) -> u8; // Changed to &self
    fn can_mode(&mut self, mode: CanMode);
    fn can_silent_mode(&mut self, val: bool);
    fn extract_standard_id(&mut self, rir: u32) -> u32;
    
    fn write(&mut self, can_id: u32, data: &[u8]) -> Result<(), CanError> ;
    fn read(&mut self, can_add: u32, data: &mut [u8], size: usize) -> Result<usize, CanError>;

    fn mail_box_empty(&mut self, mb: u8) -> bool; // Changed to &self
    fn first_empty_mailbox(&mut self) -> Option<u8>;
    //fn can_clk_enable(&mut self, val: bool);

    fn enter_filter_init(&mut self);
    fn exit_filter_init(&mut self);
    fn select_filter_mode_mask_mode(&mut self);
    fn select_filter_mode_list_mode(&mut self);
    fn fn_can_config_filter16bit_mode(&mut self);
    fn fn_can_config_filter32bit_mode(&mut self);
    fn write_filter(&mut self, filter_id: u32, filter_mask: u32);
    fn deactivate_filter(&mut self);
    fn activate_filter(&mut self);
    fn set_filter_bank(&mut self, bank: u8) -> Result<(), ()>;
    fn can_cfg(&mut self);
    fn is_normal_mode(&mut self) -> bool;
    fn set_bit_timing(&mut self, brp: u32, bs1: u32, bs2: u32, sjw: u32);
}

//************************ CAN FILTER  */

#[derive(Copy, Clone)]
pub enum CanFifo {
    Fifo0,
    Fifo1,
}

#[derive(Copy, Clone)]
pub enum CanFilterMode {
    Mask,
    List,
}

#[derive(Copy, Clone)]
pub enum CanFilterScale {
    Bits16,
    Bits32,
}

pub struct CanFilterConfig {
    pub bank: u8, // 0–13 for CAN1
    pub fifo: CanFifo,
    pub mode: CanFilterMode,
    pub scale: CanFilterScale,
    pub fr1: u32, // filter register 1
    pub fr2: u32, // filter register 2
}
