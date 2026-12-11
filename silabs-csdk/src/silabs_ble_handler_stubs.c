#include <stdint.h>

#include "sl_status.h"

uint8_t silabs_ble_adv_in_progress(void)
{
  return 0;
}

uint8_t silabs_ble_adv_fsm_read(void)
{
  return 0;
}

sl_status_t silabs_ble_start_connectable_advertising(void)
{
  return 0;
}

#if defined(SILABS_CSDK_BTMESH)
// The Mesh provisionee manages its own advertising sets. Provide defaults
// for applications that do not also use the standalone BLE advertiser.
__attribute__((weak)) uint8_t silabs_ble_adv_handle_read(void)
{
  return 0xffu;
}

__attribute__((weak)) uint8_t silabs_ble_pending_adv_start_read(void)
{
  return 0u;
}

__attribute__((weak)) void silabs_ble_pending_adv_start_clear(void)
{
}
#endif
