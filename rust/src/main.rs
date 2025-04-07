#![no_std]
#![no_main]
#![allow(clippy::missing_const_for_fn)]
#![allow(clippy::items_after_statements)]
#![allow(clippy::similar_names)]

use core::{
    mem,
    panic::PanicInfo,
    ptr::{self, addr_of_mut},
};

// the pin to toggle
const PIN_NR: isize = 1;
const TICKS_ON: u32 = 1_000_000;
const TICKS_OFF: u32 = 5_000_000;

// registers for pin configuration, setting and clearing output
// see nRF52840 Product Specification, 6.9.2, GPIO Registers
const REG_PIN_CNF: *mut u32 = 0x5000_0A00 as *mut u32;
const REG_OUTSET: *mut u32 = 0x5000_0808 as *mut u32;
const REG_OUTCLR: *mut u32 = 0x5000_080C as *mut u32;

// value to configure a pin as output pin
const PIN_CNF_DIR_OUTPUT: u32 = 1;

// symbols exported by the linker
unsafe extern "C" {
    static mut _etext: u32;
    static mut _sbss: u32;
    static _ebss: u32;
    static mut _sdata: u32;
    static _edata: u32;
}

// incomplete vector table for ARM Cortex M4
#[repr(C)]
pub struct VectorTable {
    reset_handler: fn() -> !,
    // nmi_handler: fn() -> !,
    // hard_fault_handler: fn() -> !,
    // ... more vectors ...
}

#[unsafe(link_section = ".vectors")]
#[unsafe(no_mangle)]
pub static VECTORS: VectorTable = VectorTable { reset_handler };

pub fn reset_handler() -> ! {
    unsafe {
        // initialize .bss with 0
        let mut bss_ptr = addr_of_mut!(_sbss);
        while bss_ptr < _ebss as *mut u32 {
            ptr::write_volatile(bss_ptr, mem::zeroed());
            bss_ptr = bss_ptr.offset(1);
        }

        // initialize .data (if any)
        let mut idata_ptr = addr_of_mut!(_etext);
        let mut sdata_ptr = addr_of_mut!(_sdata);
        while sdata_ptr < _edata as *mut u32 {
            ptr::write_volatile(sdata_ptr, ptr::read(idata_ptr));
            sdata_ptr = sdata_ptr.offset(1);
            idata_ptr = idata_ptr.offset(1);
        }
    }

    // jump to main function
    main()
}

fn main() -> ! {
    // configure pin as output
    unsafe {
        ptr::write_volatile(REG_PIN_CNF.offset(PIN_NR), PIN_CNF_DIR_OUTPUT);
    }

    // used to prevent the optimizer from removing the loops
    static mut DUMMY: u32 = 0;

    loop {
        // toggle led ON
        unsafe { ptr::write_volatile(REG_OUTSET, 1 << PIN_NR) }
        for t in 0..TICKS_ON {
            unsafe {
                ptr::write_volatile(addr_of_mut!(DUMMY), t);
            }
        }

        // toggle led OFF
        unsafe { ptr::write_volatile(REG_OUTCLR, 1 << PIN_NR) }
        for t in 0..TICKS_OFF {
            unsafe {
                ptr::write_volatile(addr_of_mut!(DUMMY), t);
            }
        }
    }
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}
