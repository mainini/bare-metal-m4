/* See https://learn.adafruit.com/introducing-the-adafruit-nrf52840-feather/hathach-memory-map */
MEMORY
{
  flash (rx) : ORIGIN = 0x00026000, LENGTH = 796K
  ram (rwx)  : ORIGIN = 0x20006000, LENGTH = 232K
}

SECTIONS
{
    PROVIDE(_sstack = ORIGIN(ram) + LENGTH(ram));

    /* code and initialized data. begins with stack start address */
    .text :
    {
        LONG(_sstack)
        KEEP(*(.vectors .vectors.*))
        *(.text.*)
        *(.rodata.*)
        _etext = .;
    } > flash

    /* uninitialized data */
    .bss (NOLOAD) :
    {
        _sbss = . ;
        *(.bss .bss.*)
        *(COMMON)
        _ebss = . ;
    } > ram

    /* initialized data */
    .data :
    {
        _sdata = .;
        *(.data*);
        _edata = .;
    } > ram AT >flash
}
