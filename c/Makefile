EXEC    = main

CC      = arm-none-eabi-gcc
LD      = arm-none-eabi-ld
OBJCOPY = arm-none-eabi-objcopy
OBJDUMP = arm-none-eabi-objdump
SIZE    = arm-none-eabi-size
UF2CONV = uf2conv.py

# Note: -ffunction-sections and -fdata-sections interacts with ld's
#       --gc-sections and may lead to further link time optimization / smaller
#       binaries
# For Cortex-specific flags, see /usr/share/doc/gcc-arm-none-eabi/readme.txt.gz
CFLAGS=-std=c11 -Wall -Wextra -Wpedantic -O3 \
       -nostdlib -ffreestanding -ffunction-sections -fdata-sections \
       -mthumb -mcpu=cortex-m4 -mfloat-abi=hard -mfpu=fpv4-sp-d16
LDFLAGS += -Wl,--gc-sections -Wl,--print-memory-usage -T layout.ld

# Application address, depends on Nordic SoftDevice installed with the boot-
# loader. Adafruit nRF52 Bootloader currently ships with S140 v6.1.1. See also:
# https://infocenter.nordicsemi.com/topic/sds_s140/SDS/s1xx/mem_usage/mem_resource_reqs.html
UF2BASE = 0x26000

.PHONY: all
all: $(EXEC).bin $(EXEC).uf2 $(EXEC).lst

$(EXEC).bin: $(EXEC)
	$(OBJCOPY) $< $@ -O binary
	$(SIZE) -A $<

$(EXEC).uf2: $(EXEC).bin
	$(UF2CONV) -f 0xADA52840 --base $(UF2BASE) --output $@ $<

$(EXEC).lst: $(EXEC)
	$(OBJDUMP) -D $< > $@

.PHONY: clean
clean:
	rm -f $(EXEC)
	rm -f $(EXEC).bin
	rm -f $(EXEC).uf2
	rm -f $(EXEC).lst
