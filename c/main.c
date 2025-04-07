#include <stdbool.h>
#include <stdint.h>

// the pin to toggle
#define PIN_NR (1)
#define TICKS_ON (1000000)
#define TICKS_OFF (5000000)

// registers for pin configuration, setting and clearing output
// see nRF52840 Product Specification, 6.9.2, GPIO Registers
#define REG_PIN_CNF ((uint32_t *)0x50000a00)
#define REG_OUTSET ((uint32_t *)0x50000808)
#define REG_OUTCLR ((uint32_t *)0x5000080C)

// value to configure a pin as output pin
#define PIN_CNF_DIR_OUTPUT 1

// symbols exported by the linker
extern uint32_t _etext;
extern uint32_t _sbss;
extern uint32_t _ebss;
extern uint32_t _sdata;
extern uint32_t _edata;

// prototypes for functions below
void reset_handler(void);
void main(void);

// incomplete vector table for ARM Cortex M4
struct VectorTable {
  void (*reset_handler)(void);
  // void (*nmi_handler)(void);
  // void (*hard_fault_handler)(void);
  // ... more vectors ...
};

__attribute__((section(".vectors"))) const struct VectorTable vectors = {
    .reset_handler = reset_handler,
};

void reset_handler(void) {
  // initialize .bss with 0
  uint32_t *bss_ptr = &_sbss;
  while (bss_ptr < &_ebss) {
    *bss_ptr = 0;
    bss_ptr++;
  }

  // initialize .data (if any)
  uint32_t *idata_ptr = &_etext;
  uint32_t *sdata_ptr = &_sdata;
  while (sdata_ptr < &_edata) {
    *sdata_ptr = *idata_ptr;
    sdata_ptr++;
    idata_ptr++;
  }

  // jump to main function
  main();
}

void main(void) {
  uint32_t *reg_pin_cnf = REG_PIN_CNF + PIN_NR;
  uint32_t *reg_outset = REG_OUTSET;
  uint32_t *reg_outclr = REG_OUTCLR;

  // configure pin as output
  *reg_pin_cnf = PIN_CNF_DIR_OUTPUT;

  // prevent compiler from optimizing the loops away
  static volatile uint32_t counter;

  while (true) {
    // toggle led ON
    *reg_outset = 1 << PIN_NR;
    for (counter = 0; counter < TICKS_ON; counter++)
      ;

    // toggle led OFF
    *reg_outclr = 1 << PIN_NR;
    for (counter = 0; counter < TICKS_OFF; counter++)
      ;
  }
}
