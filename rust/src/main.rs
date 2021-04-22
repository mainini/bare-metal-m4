#![no_std]
#![no_main]

use core::{mem, panic::PanicInfo, ptr};

// the pin to toggle
const PIN_NR: isize = 6;
const TICKS_ON: u32 = 100000;
const TICKS_OFF: u32 = 5000000;

// registers for pin configuration, setting and clearing output
// see nRF52840 Product Specification, 6.9.2, GPIO Registers
const REG_PIN_CNF: *mut u32 = 0x5000_0700 as *mut u32;
const REG_OUTSET: *mut u32 = 0x5000_0508 as *mut u32;
const REG_OUTCLR: *mut u32 = 0x5000_050C as *mut u32;

// value to configure a pin as output pin
const PIN_CNF_DIR_OUTPUT: u32 = 0x0000_0001;

// symbols exported by the linker
extern "C" {
    static mut _etext: u32;
    static mut _sbss: u32;
    static mut _ebss: u32;
    static mut _sdata: u32;
    static mut _edata: u32;
}

// incomplete vector table for ARM Cortex M4
#[repr(C)]
pub struct VectorTable {
    reset_handler: fn() -> !,
    // nmi_handler: fn() -> !,
    // hard_fault_handler: fn() -> !,
    // ... more vectors ...
}

#[link_section = ".vectors"]
#[no_mangle]
pub static VECTORS: VectorTable = VectorTable { reset_handler };

pub fn reset_handler() -> ! {
    unsafe {
        // initialize .bss with 0
        let mut bss_ptr: *mut u32 = &mut _sbss;
        while bss_ptr < &mut _ebss as *mut u32 {
            ptr::write_volatile(bss_ptr, mem::zeroed());
            bss_ptr = bss_ptr.offset(1);
        }

        // initialize .data (if any)
        let mut idata_ptr: *mut u32 = &mut _etext;
        let mut sdata_ptr: *mut u32 = &mut _sdata;
        while sdata_ptr < &mut _edata as *mut u32 {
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
        unsafe { ptr::write_volatile(REG_OUTCLR, 1 << PIN_NR) }
        for t in 0..TICKS_ON {
            unsafe {
                ptr::write_volatile(&mut DUMMY, t);
            }
        }

        // toggle led OFF
        unsafe { ptr::write_volatile(REG_OUTSET, 1 << PIN_NR) }
        for t in 0..TICKS_OFF {
            unsafe {
                ptr::write_volatile(&mut DUMMY, t);
            }
        }
    }
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}
