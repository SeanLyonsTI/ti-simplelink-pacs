MEMORY
{
  /* NOTE 1 K = 1 KiBi = 1024 bytes */
  /* Application is stored in and executes from internal flash.
     The last 96K (0xE8000-0xFFFFF) holds the HSM firmware. */
  FLASH (RX) : ORIGIN = 0x0, LENGTH = 0x100000 - 0x18000
  /* Customer Configuration Area (CCFG) */
  FLASH_CCFG (RX) : ORIGIN = 0x4E020000, LENGTH = 0x800
  /* Security Configuration Area (SCFG) - specific to cc27xxx10 */
  FLASH_SCFG (RX) : ORIGIN = 0x4E040000, LENGTH = 0x400
  RAM : ORIGIN = 0x20000000, LENGTH = 162K
}

SECTIONS
{
    .ccfg :
    {
        KEEP(*(.ccfg));
    } > FLASH_CCFG

    .scfg :
    {
        KEEP(*(.scfg));
    } > FLASH_SCFG
}