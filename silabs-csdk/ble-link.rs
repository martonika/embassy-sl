// Linker glue shared by firmware using the Embassy BLE runtime.
pub fn link_ble_runtime() {
    println!("cargo:rustc-link-arg-bins=-usilabs_force_rail_ble_phys");
    for symbol in [
        "sl_btctrl_init_functional",
        "ubt_run",
        "hci_le_set_extended_advertising_enable",
        "hci_le_set_extended_advertising_parameters",
        "usch_ScheduleProcess",
        "sl_btctrl_raise_events",
        "bg_message_queue_wait_time",
    ] {
        println!("cargo:rustc-link-arg-bins=--wrap={symbol}");
    }

    // SYSRTC_APP belongs to the Embassy time driver and is not included here.
    for vector in [
        "AGC",
        "BUFC",
        "EMUDG",
        "FRC_PRI",
        "FRC",
        "MODEM",
        "PROTIMER",
        "RAC_RSM",
        "RAC_SEQ",
        "HOSTMAILBOX",
        "SYNTH",
        "RFECA0",
        "RFECA1",
        "SYSRTC_SEQ",
    ] {
        println!("cargo:rustc-link-arg-bins=-u{vector}");
        println!("cargo:rustc-link-arg-bins=-u{vector}_IRQHandler");
    }
}
