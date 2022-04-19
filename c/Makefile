APP     = main

CC      = arm-none-eabi-gcc
LD      = arm-none-eabi-ld
OBJCOPY = arm-none-eabi-objcopy
OBJDUMP = arm-none-eabi-objdump
SIZE    = arm-none-eabi-size
UF2CONV = uf2conv.py

# Application address, depends on Nordic SoftDevice, this is for S140v6
# See https://github.com/adafruit/Adafruit_nRF52_Bootloader#making-your-own-uf2 and
# https://infocenter.nordicsemi.com/topic/com.nordic.infocenter.s140.api.v6.1.1/index.html
# (API Reference -> SoftDevice Manager API -> Defines -> SD_FLASH_SIZE (+MBR_SIZE)
UF2BASE = 0x26000

# Note: -ffunction-sections and -fdata-sections interacts with ld's
#       --gc-sections and may lead to further link time optimization / smaller
#       binaries
# For Cortex-specific flags, see /usr/share/doc/gcc-arm-none-eabi/readme.txt.gz
CFLAGS=-std=c11 -Wall -Wextra -Wpedantic -O3 \
       -nostdlib -ffreestanding -ffunction-sections -fdata-sections \
       -mthumb -mcpu=cortex-m4 -mfloat-abi=hard -mfpu=fpv4-sp-d16
LDFLAGS += -Wl,--gc-sections -Wl,--print-memory-usage -T layout.ld

.PHONY: all
all: $(APP).bin $(APP).uf2 $(APP).lst

$(APP).bin: $(APP).elf
	$(OBJCOPY) $< $@ -O binary
	$(SIZE) -A $<

$(APP).lst: $(APP).elf
	$(OBJDUMP) -D $< > $@

$(APP).uf2: $(APP).bin
	$(UF2CONV) -f 0xADA52840 --base $(UF2BASE) --output $(APP).uf2 $(APP).bin

$(APP).elf: $(APP).c
	$(CC) $(CFLAGS) $^ $(LDFLAGS) -o $@

.PHONY: clean
clean:
	rm -f $(APP).elf
	rm -f $(APP).bin
	rm -f $(APP).uf2
	rm -f $(APP).lst
