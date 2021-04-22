MEMORY
{
  flash (rx) : ORIGIN = 0x00010000, LENGTH = 512K
  ram (rwx)  : ORIGIN = 0x20000000, LENGTH = 256K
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
