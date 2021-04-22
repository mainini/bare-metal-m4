BIN=main

CC=arm-none-eabi-gcc
LD=arm-none-eabi-ld
OCPY=arm-none-eabi-objcopy
ODUMP=arm-none-eabi-objdump
SZ=arm-none-eabi-size

# Note: -ffunction-sections and -fdata-sections interacts with ld's
#       --gc-sections and may lead to further link time optimization / smaller
#       binaries
# For Cortex-specific flags, see /usr/share/doc/gcc-arm-none-eabi/readme.txt.gz
CFLAGS=-Wall -Wextra -pedantic -O2 \
       -nostdlib -ffreestanding -ffunction-sections -fdata-sections \
       -mthumb -mcpu=cortex-m4 -mfloat-abi=hard -mfpu=fpv4-sp-d16
LDFLAGS += -Wl,--gc-sections -Wl,--print-memory-usage -T layout.ld

.PHONY: all
all: $(BIN).bin $(BIN).lst

$(BIN).elf: $(BIN).c
	$(CC) $(CFLAGS) $^ $(LDFLAGS) -o $@

$(BIN).bin: $(BIN).elf
	$(OCPY) $< $@ -O binary
	$(SZ) -A $<

$(BIN).lst: $(BIN).elf
	$(ODUMP) -D $< > $@

.PHONY: clean
clean:
	rm -f $(BIN).elf
	rm -f $(BIN).bin
	rm -f $(BIN).lst
