use core::sync::atomic::{AtomicBool, AtomicU8, Ordering};

use embassy_silabs::btmesh::raw::{
    sl_btmesh_evt_generic_server_client_request_id as GENERIC_SERVER_REQUEST,
    sl_btmesh_evt_node_initialized_id as NODE_INITIALIZED, sl_btmesh_evt_node_initialized_t,
    sl_btmesh_evt_node_provisioned_id as NODE_PROVISIONED, sl_btmesh_evt_node_provisioned_t,
    sl_btmesh_msg_t, sl_btmesh_node_get_uuid, sl_btmesh_node_init,
    sl_btmesh_node_start_unprov_beaconing, uuid_128,
};

static NODE_INIT_PENDING: AtomicBool = AtomicBool::new(false);
static BEACON_START_PENDING: AtomicBool = AtomicBool::new(false);

#[repr(u8)]
enum MeshStatus {
    Starting,
    Beaconing,
    Provisioned,
    StartFailed,
}

static STATUS: AtomicU8 = AtomicU8::new(MeshStatus::Starting as u8);

fn set_status(status: MeshStatus) {
    STATUS.store(status as u8, Ordering::Relaxed);
}

pub fn display_status() -> &'static str {
    match STATUS.load(Ordering::Relaxed) {
        x if x == MeshStatus::Beaconing as u8 => "Unprovisioned\nBeaconing...",
        x if x == MeshStatus::Provisioned as u8 => "Provisioned",
        x if x == MeshStatus::StartFailed as u8 => "Mesh start failed",
        _ => "Starting Mesh...",
    }
}

// Public bearer mask: bit 0 is PB-ADV and bit 1 is PB-GATT.
const PROVISIONING_BEARERS: u8 = 0b11;

pub fn on_ble_boot() {
    crate::onoff::reset();
    set_status(MeshStatus::Starting);
    BEACON_START_PENDING.store(false, Ordering::Relaxed);
    NODE_INIT_PENDING.store(true, Ordering::Relaxed);
}

// Run on the same executor task as the event pump, after BLE startup is complete.
pub fn init_node_if_pending() {
    if NODE_INIT_PENDING.swap(false, Ordering::Relaxed) {
        let status = unsafe { sl_btmesh_node_init() };
        if status != 0 {
            set_status(MeshStatus::StartFailed);
            defmt::error!("mesh node init failed: {=u32:#x}", status);
        }
    }
}

pub fn take_pending_beacon_start() -> bool {
    BEACON_START_PENDING.swap(false, Ordering::Relaxed)
}

pub fn start_advertising() -> bool {
    let mut uuid = uuid_128 { data: [0; 16] };
    let status = unsafe { sl_btmesh_node_get_uuid(&mut uuid) };
    if status == 0 {
        defmt::info!(
            "mesh provisioning UUID (advertisement order): {=[u8]:02x}",
            uuid.data.as_slice()
        );
    } else {
        defmt::warn!("mesh UUID read failed: {=u32:#x}", status);
    }
    let status = unsafe { sl_btmesh_node_start_unprov_beaconing(PROVISIONING_BEARERS) };
    if status == 0 {
        set_status(MeshStatus::Beaconing);
        defmt::info!("mesh unprovisioned beaconing start accepted (PB-ADV + PB-GATT)");
        true
    } else {
        set_status(MeshStatus::StartFailed);
        defmt::error!("mesh provisioning beacon start failed: {=u32:#x}", status);
        false
    }
}

const fn sl_bt_msg_id(header: u32) -> u32 {
    header & 0xffff00f8
}

/// Handle Mesh lifecycle events after the SDK provisionee sees them.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sl_btmesh_on_event(evt: *mut sl_btmesh_msg_t) {
    if evt.is_null() {
        return;
    }
    match sl_bt_msg_id(unsafe { (*evt).header }) {
        NODE_INITIALIZED => {
            // The SDK packs the message, so read the payload without taking a reference.
            let payload = unsafe {
                (&raw const (*evt).data.evt_node_initialized)
                    .cast::<sl_btmesh_evt_node_initialized_t>()
                    .read_unaligned()
            };
            let provisioned = payload.provisioned != 0;
            defmt::info!("mesh node initialized; provisioned={}", provisioned);
            if provisioned {
                set_status(MeshStatus::Provisioned);
                crate::onoff::request_init();
            } else {
                BEACON_START_PENDING.store(true, Ordering::Relaxed);
            }
        }
        NODE_PROVISIONED => {
            let payload = unsafe {
                (&raw const (*evt).data.evt_node_provisioned)
                    .cast::<sl_btmesh_evt_node_provisioned_t>()
                    .read_unaligned()
            };
            let address = payload.address;
            set_status(MeshStatus::Provisioned);
            crate::onoff::request_init();
            defmt::info!("mesh provisioning completed; address={=u16:#x}", address);
        }
        GENERIC_SERVER_REQUEST => unsafe { crate::onoff::on_request(evt) },
        _ => {}
    }
}
