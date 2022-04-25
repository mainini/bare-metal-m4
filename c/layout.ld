/*
  See https://learn.adafruit.com/introducing-the-adafruit-nrf52840-feather/hathach-memory-map
  and https://infocenter.nordicsemi.com/topic/sds_s140/SDS/s1xx/mem_usage/mem_resource_reqs.html
*/
MEMORY
{
  FLASH (rx) : ORIGIN = 0x00026000, LENGTH = 796K
  RAM (rwx)  : ORIGIN = 0x20006000, LENGTH = 232K
}

SECTIONS
{
    PROVIDE(_sstack = ORIGIN(RAM) + LENGTH(RAM));

    /* code and initialized data. begins with stack start address */
    .text :
    {
        LONG(_sstack)
        KEEP(*(.vectors .vectors.*))
        *(.text.*)
        *(.rodata.*)
        _etext = .;
    } > FLASH

    /* uninitialized data */
    .bss (NOLOAD) :
    {
        _sbss = . ;
        *(.bss .bss.*)
        *(COMMON)
        _ebss = . ;
    } > RAM

    /* initialized data */
    .data :
    {
        _sdata = .;
        *(.data*);
        _edata = .;
    } > RAM AT >FLASH
}
