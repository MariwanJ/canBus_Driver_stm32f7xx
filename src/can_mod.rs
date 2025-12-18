#![allow(non_snake_case)]

use cortex_m::asm::nop;
use cortex_m_semihosting::nr::ELAPSED;
use stm32f7::stm32f767::rcc::APB1ENR;

use stm32f7xx_hal::can::Can;
use stm32f7xx_hal::pac::{ self, CAN1, CAN2, CAN3 };
use stm32f7xx_hal::rcc::APB1;

use crate::can_mod_h::*;

macro_rules! impl_operations {
    ($can_type:ty, $default_bank:expr) => {
        impl<T, R> Constructor<$can_type, T, R> for CanStruct<$can_type, T, R> {
            fn new(can_instance: $can_type, pins: CanPins<T, R>) -> Self {
                let mut can_struct =CanStruct { can: can_instance, pins, filter_bank: $default_bank};
                can_struct.can_cfg();
                can_struct
            }

    fn can_cfg(&mut self) {

    self.can_init(true); 

    self.set_bit_timing(6,15,2,1); //500Mhz (See CubeMX configuration )
    // Configure CAN bit timing, mode, loopback, silent etc.
    self.can_mode(CanMode::Normal);
    // Enter filter init mode
    self.enter_filter_init();  

    // Deactivate filter bank before configuring
    self.deactivate_filter();

    // Configure filter
    self.select_filter_mode_mask_mode();    // or list mode
    self.fn_can_config_filter32bit_mode();  // or 16-bit
    self.write_filter(0x0000_0000, 0x0000_0000); // accept-all

    // Activate filter bank
    self.activate_filter();

    // Exit filter init mode
    self.exit_filter_init();  // your 'filter()' wrapper with FINIT=0

    //  Exit CAN init mode - CAN is now normal
    self.can_init(false);  
    }        


    fn set_bit_timing( &mut self,    brp: u32,    bs1:u32,    bs2:u32,    sjw: u32) {
        const BRP_MASK: u32 = 0x3ff << 0;  // bits 9:0
        const BS1_MASK: u32 = 0x0f << 16;  // bits 19:16
        const BS2_MASK: u32 = 0x07 << 20;  // bits 22:20
        const SJW_MASK: u32 = 0x03 << 24;  // bits 25:24

        self.can.btr.modify(|r, w| unsafe {
            let bits = r.bits();
            let new_bits =
                (bits & !(BRP_MASK | BS1_MASK | BS2_MASK | SJW_MASK)) |
                ((brp - 1) << 0) |
                ((bs1 - 1) << 16) |
                ((bs2 - 1) << 20) |
                ((sjw - 1) << 24);
            w.bits(new_bits)
            });
        }

    fn can_init(&mut self, enter_init: bool) {
        if enter_init {
            // Enter init
            self.can.mcr.modify(|_, w| w.inrq().set_bit());
            while self.can.msr.read().inak().bit_is_clear() {}
        } else {
            // Clear sleep first
            self.can.mcr.modify(|_, w| w.sleep().clear_bit());
            while self.can.msr.read().slak().bit_is_set() {}

            // Exit init
            self.can.mcr.modify(|_, w| w.inrq().clear_bit());
            while self.can.msr.read().inak().bit_is_set() {}
        }
    }


    fn mail_box_empty(&mut self, mb: u8) -> bool {
        let tsr = self.can.tsr.read().bits();
        match mb {
            0 => (tsr & (1 << 26)) != 0, // TME0 set => mailbox 0 empty
            1 => (tsr & (1 << 27)) != 0, // TME1
            2 => (tsr & (1 << 28)) != 0, // TME2
            _ => false,
        }
    }
    fn first_empty_mailbox(&mut self) -> Option<u8> {
        for mb in 0..3 {
            if self.mail_box_empty(mb) {
                return Some(mb);
            }
        }
        None
    }


    fn can_master_reset(&mut self) {
        //CAN1->MCR|=(1<<15); 		//  Bit 15 RESET: bxCAN software master reset
        self.can.mcr.modify(|r, w| unsafe { w.bits(r.bits() | (1 << 15)) });
    }

    fn transmission_ok(&mut self, ch: u8) -> bool {
        match ch {
            0 => {
                let flag: bool = (self.can.tsr.read().bits() & (1 << 3)) == 0;
                flag //transmission success if = 1
            }
            1 => {
                let flag: bool = (self.can.tsr.read().bits() & (1 << 11)) == 0;
                flag //transmission success if = 1
            }
            2 => {
                let flag: bool = (self.can.tsr.read().bits() & (1 << 19)) == 0;
                flag //transmission success if = 1
            }
            _ => false, // Default : Invalid mailbox number
        }
    }

    fn fifo_over_run(&mut self, ch: usize) -> bool {
        if ch == 1 || ch == 2 {
            //   return(CAN1->RF0R & (1 << 4));
            //let re = self.can.rfr[ch].read();
            let flag_set: bool = (self.can.rfr[ch].read().bits() & (1 << 4)) != 0;
            return flag_set;
        }
        false // Handle invalid
    }


    fn use_can32bit_scale(&mut self, val: bool) {
        //Works only when  CAN1->FMR (1<<0)  -- Filter initialization mode
        if val {
            self.can.fs1r.modify(|r, w| {
                unsafe { w.bits(r.bits() | (1 << 27)) }
            });
        } else {
            self.can.fs1r.modify(|r, w| {
                unsafe { w.bits(r.bits() & !(1 << 27)) }
            });
        }
    }

    fn transmission_err(&mut self, ch: u8) -> bool {
        let tsr = self.can.tsr.read().bits();

        match ch {
            0 => (tsr & (1 << 1)) != 0,
            1 => (tsr & (1 << 9)) != 0,
            2 => (tsr & (1 << 17)) != 0,
            _ => false,
        }
    }

    fn enable_err_interrupt(&mut self, val: bool) {
        //CAN1->IER |= (1<<15);
        if val {
            self.can.ier.modify(|r, w| {
                unsafe { w.bits(r.bits() | (1 << 15)) }
            });
        } else {
            self.can.ier.modify(|r, w| {
                unsafe { w.bits(r.bits() & !(1 << 15)) }
            });
        }
    }
    fn enable_fifo_pending_interrupt(&mut self, _cha: u8, val: bool) {
        //FIFO 1&2 message pending interrupt enable
        /*
        - The FIFO 0 interrupt can be generated by the following events:
        – Reception of a new message, FMP0 bits in the CAN_RF0R register are not ‘00’.
        – FIFO0 full condition, FULL0 bit in the CAN_RF0R register set.
        – FIFO0 overrun condition, FOVR0 bit in the CAN_RF0R register set.
        */
        if val {
            self.can.ier.modify(|r, w| {
                unsafe { w.bits(r.bits() | (1 << 4)) }
            });
        } else {
            self.can.ier.modify(|r, w| {
                unsafe { w.bits(r.bits() & !(1 << 4)) }
            });
        }
    }
    fn reset_last_error(&mut self) {
        self.can.esr.modify(|r, w| {
            unsafe { w.bits(r.bits() | 0b111) }
        });
    }
    fn get_last_error(&mut self) -> u8 {
        let result: u8 = ((self.can.esr.read().bits() >> 4) & 0b1111) as u8;
        result
    }
    //Remember to call this between can_init (true) & can_init(false) 
   fn can_mode(&mut self, mode: CanMode) {
    // Exit init and sleep mode
    match mode {
        CanMode::Normal => {

            self.can.mcr.modify(|r, w| unsafe { w.bits(r.bits() & !0x3) });
            self.can_init(false);
            // Wait until INAK cleared
            let mut counter = 0;
            while self.can.msr.read().bits() & 0x1 != 0 {
                counter += 1;
                if counter >= 1000 { break; }
            }
        }

        CanMode::Sleep => {
            self.can.mcr.modify(|r, w| unsafe { w.bits(r.bits() | 0x2) });
        }

        CanMode::TestSilent => {

            self.can.mcr.modify(|r, w| unsafe { w.bits(r.bits() & !0x3) });
            self.can.btr.modify(|r, w| unsafe { w.bits((r.bits() & !(0b11 << 30)) | (1 << 31)) });
        }

        CanMode::TestLoopback => {
            self.can.mcr.modify(|r, w| unsafe { w.bits(r.bits() & !0x3) });
            self.can.btr.modify(|r, w| unsafe { w.bits((r.bits() & !(0b11 << 30)) | (1 << 30)) });
        }

        CanMode::TestLoopbackSilent => {
            self.can.mcr.modify(|r, w| unsafe { w.bits(r.bits() & !0x3) });
            self.can.btr.modify(|r, w| unsafe { w.bits(r.bits() | (0b11 << 30)) });
        }
        }
    }

    fn extract_standard_id(&mut self, rir: u32) -> u32 {
        let fr1_bits = rir;
        let ide = (fr1_bits >> 2) & 0x1;
        let mut id = 0;
        if ide == 0 {
            // standard ID
            id = (fr1_bits >> 21) & 0x7ff; // 11-bit standard ID
        } else {
            // extended ID
            id = (fr1_bits >> 3) & 0x1fff_ffff; // 29-bit extended ID
        }
        id
    }

    fn write(&mut self, can_id: u32, data: &[u8]) -> Result<(), CanError> {
        // Limit payload to 8 bytes
        let len = data.len().min(8);
        if len == 0 {
            return Err(CanError::TransmissionError);
        }

        let std_id = can_id & 0x7FF; // standard ID

        // -------------------------------
        // 1. Find first empty mailbox
        // -------------------------------
        let mailbox = match (0..3).find(|&mb| self.mail_box_empty(mb)) {
            Some(mb) => mb,
            None => return Err(CanError::MailboxBusy),
        };

        // -------------------------------
        // 2. Build data registers
        // -------------------------------
        let mut tdlr: u32 = 0;
        let mut tdhr: u32 = 0;
        for (i, &b) in data.iter().take(len).enumerate() {
            if i < 4 {
                tdlr |= (b as u32) << (8 * i);
            } else {
                tdhr |= (b as u32) << (8 * (i - 4));
            }
        }

        // -------------------------------
        // 3. Configure mailbox
        // -------------------------------
        self.can.tx[mailbox as usize ].tir.write(|w| unsafe { w.bits(std_id << 21) }); // standard ID, data frame
        self.can.tx[mailbox as usize ].tdtr.write(|w| unsafe { w.dlc().bits(len as u8) }); // DLC
        self.can.tx[mailbox as usize ].tdlr.write(|w| unsafe { w.bits(tdlr) }); // lower 4 bytes
        self.can.tx[mailbox as usize ].tdhr.write(|w| unsafe { w.bits(tdhr) }); // upper 4 bytes

        // -------------------------------
        // 4. Request transmission
        // -------------------------------
        self.can.tx[mailbox as usize].tir.modify(|_, w| w.txrq().set_bit());

        // -------------------------------
        // 5. Wait for completion
        // -------------------------------
        let mut timeout = 1_000_000;
        while self.can.tsr.read().bits() & (1 << (mailbox + 0)) == 0 { // RQCPx
            timeout -= 1;
            if timeout == 0 {
                return Err(CanError::TransmissionError);
            }
        }

        // -------------------------------
        // 6. Check transmission result
        // -------------------------------
        let tsr = self.can.tsr.read();
        let txok = match mailbox {
            0 => tsr.txok0().bit_is_set(),
            1 => tsr.txok1().bit_is_set(),
            2 => tsr.txok2().bit_is_set(),
            _ => false,
        };

        if !txok {
            let lec = self.can.esr.read().lec().bits();
            return match lec {
                1 => Err(CanError::Stuff_001),
                2 => Err(CanError::Form_010),
                3 => Err(CanError::Acknowledgment_011),
                4 => Err(CanError::Bit_100),
                5 => Err(CanError::Bit_101),
                6 => Err(CanError::CRC_110),
                7 => Err(CanError::Set_111),
                _ => Err(CanError::TransmissionError),
            };
        }
        Ok(())
    }


    fn read(&mut self, can_add: u32, data: &mut [u8], size: usize) -> Result<usize, CanError> {
        // Sanity check: buffer must be large enough
        if data.len() < size {
            return Err(CanError::BufferTooSmall);
        }

        // Iterate over all RX FIFOs (0..2)
        for fifo in 0..2 {
            let rfr = self.can.rfr[fifo].read().bits();
            let pending = (rfr & 0b11) as usize; // FMPx: bits 0-1

            if pending == 0 {
                continue; // no messages in this FIFO
            }

            // Extract ID from RX mailbox
            let rir = self.can.rx[fifo].rir.read().bits();
            let id = self.extract_standard_id(rir);

            if id != can_add {
                // Release FIFO output mailbox so it advances
                self.can.rfr[fifo].modify(|r, w| unsafe { w.bits(r.bits() | (1 << 5)) }); // RFOMx
                continue; // check next FIFO
            }

            // Determine how many bytes to copy
            let dlc = (self.can.rx[fifo].rdtr.read().bits() & 0x0F) as usize;
            let to_copy = dlc.min(size).min(data.len()).min(8);

            // Read data registers
            let rdlr = self.can.rx[fifo].rdlr.read().bits();
            let rdhr = self.can.rx[fifo].rdhr.read().bits();

            for i in 0..to_copy {
                data[i] = if i < 4 {
                    ((rdlr >> (i * 8)) & 0xFF) as u8
                } else {
                    ((rdhr >> ((i - 4) * 8)) & 0xFF) as u8
                };
            }

            // Release FIFO output mailbox (RFOMx)
            self.can.rfr[fifo].modify(|r, w| unsafe { w.bits(r.bits() | (1 << 5)) });

            return Ok(to_copy); // successfully read message
        }

        // No matching message found in any FIFO
        Err(CanError::NoMessage)
    }


    fn can_silent_mode(&mut self, val: bool) {
        if val {
            self.can.btr.modify(|r, w| unsafe { w.bits(r.bits() | (1 << 31)) });
        } else {
            self.can.btr.modify(|r, w| unsafe { w.bits(r.bits() & !(1 << 31)) });
        }
    }
    fn is_normal_mode(&mut self) -> bool {
        // Check if both SLAK (Bit 1) and INAK (Bit 0) are both 0
       // (self.can.msr.read().bits() & 0b11) == 0 // Check the lowest two bits
         let msr = self.can.msr.read();
        !msr.inak().bit() && !msr.slak().bit()
    }
    

// FILTER
/*
    filter_bank : It selects which hardware filter is configured.
    CAN1        0 to 13   (14 banks)
    CAN2        14 to 27  (14 banks)
    CAN3        0 to 27   (28 filter banks total)

*/
    fn enter_filter_init(&mut self) {
        self.can.fmr.modify(|_, w| w.finit().set_bit());
    }

    fn exit_filter_init(&mut self) {
        self.can.fmr.modify(|_, w| w.finit().clear_bit());
    }

    fn fn_can_config_filter16bit_mode(&mut self) {

        self.can.fs1r.modify(|r, w| unsafe { w.bits(r.bits() & !(1 << self.filter_bank.bank)) });
    }

    fn fn_can_config_filter32bit_mode(&mut self) {

        self.can.fs1r.modify(|r, w| unsafe { w.bits(r.bits() | (1 << self.filter_bank.bank)) });
    }

    fn select_filter_mode_mask_mode(&mut self) {

        self.can.fm1r.modify(|r, w| unsafe { w.bits(r.bits() & !(1 << self.filter_bank.bank)) });
    }

    fn select_filter_mode_list_mode(&mut self) {

        self.can.fm1r.modify(|r, w| unsafe { w.bits(r.bits() | (1 << self.filter_bank.bank)) });
    }

    fn deactivate_filter(&mut self) {

        self.can.fa1r.modify(|r, w| unsafe { w.bits(r.bits() & !(1 << self.filter_bank.bank)) });
    }

    fn activate_filter(&mut self) {

        self.can.fa1r.modify(|r, w| unsafe { w.bits(r.bits() | (1 << self.filter_bank.bank)) });
    }

    fn set_filter_bank(&mut self, bank: u8) -> Result<(), ()> {
        if bank >= self.filter_bank.bank_min && bank <= self.filter_bank.bank_max {
            self.filter_bank.bank = bank;
            Ok(())
        } else {
            Err(())
        }
    }

    fn write_filter(&mut self, filter_id: u32, filter_mask: u32) {
            let bank = self.filter_bank.bank as usize;
            self.can.fb[bank].fr1.write(|w| unsafe { w.bits(filter_id) });
            self.can.fb[bank].fr2.write(|w| unsafe { w.bits(filter_mask) });
            }
    
    }
    };
}

// Apply macro for all CAN peripherals
impl_operations!(pac::CAN1, FILTER { bank: 0, bank_min: 0, bank_max: 13 });
impl_operations!(pac::CAN3, FILTER { bank: 0, bank_min: 0, bank_max: 13 });

impl_operations!(pac::CAN2, FILTER { bank: 0, bank_min: 14, bank_max: 14 });
