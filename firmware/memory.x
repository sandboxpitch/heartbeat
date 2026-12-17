MEMORY
{
  /* nRF52840: 1 MB flash, 256 KB RAM. The Nordic BLE controller (nrf-sdc)
     is linked as a library, so no region is reserved for a SoftDevice. */
  FLASH : ORIGIN = 0x00000000, LENGTH = 1024K
  RAM   : ORIGIN = 0x20000000, LENGTH = 256K
}
