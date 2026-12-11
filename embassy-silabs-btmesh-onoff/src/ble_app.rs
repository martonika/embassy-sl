use silabs_bluetooth_sys::{
    bd_addr, sl_bt_evt_system_boot_id, sl_bt_gap_get_identity_address, sl_bt_msg_t,
};

#[unsafe(no_mangle)]
pub unsafe extern "C" fn sl_bt_on_event(evt: *mut sl_bt_msg_t) {
    if evt.is_null() || unsafe { (*evt).header } & 0xffff00f8 != sl_bt_evt_system_boot_id {
        return;
    }

    crate::mesh_app::on_ble_boot();
    let mut address = bd_addr { addr: [0; 6] };
    let mut address_type = 0;
    let status = unsafe { sl_bt_gap_get_identity_address(&mut address, &mut address_type) };
    if status == 0 {
        crate::ble_runtime::set_ble_addr(address.addr);
        crate::ble_runtime::log_ble_identity();
    } else {
        defmt::warn!("BLE identity read failed: {=u32:#x}", status);
    }
}
