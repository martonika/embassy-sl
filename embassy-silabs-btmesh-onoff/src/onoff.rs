use core::cell::RefCell;
use core::sync::atomic::{AtomicBool, AtomicU8, Ordering::Relaxed};

use cortex_m::interrupt::{Mutex, free};
use embassy_silabs::btmesh::raw::*;
use embassy_time::{Duration, Instant};

const ELEMENT: u16 = 0;
const SERVER: u16 = 0x1000;
const CLIENT: u16 = 0x1001;
// Generic OnOff has type 0 in both SDK request and state encodings.
const ONOFF: u8 = 0;
const RESPONSE_REQUIRED: u16 = 1 << 1;
const NON_RELAYED: u16 = 1;
const PUBLISH_NOT_CONFIGURED: u32 = 0x0514;

struct Transition {
    target: u8,
    deadline: Instant,
}

static INIT_PENDING: AtomicBool = AtomicBool::new(false);
static CLIENT_READY: AtomicBool = AtomicBool::new(false);
static SERVER_READY: AtomicBool = AtomicBool::new(false);
static PRESENT: AtomicU8 = AtomicU8::new(0);
static TID: AtomicU8 = AtomicU8::new(0);
static TRANSITION: Mutex<RefCell<Option<Transition>>> = Mutex::new(RefCell::new(None));

pub fn reset() {
    INIT_PENDING.store(false, Relaxed);
    CLIENT_READY.store(false, Relaxed);
    SERVER_READY.store(false, Relaxed);
    PRESENT.store(0, Relaxed);
    free(|cs| TRANSITION.borrow(cs).replace(None));
}

pub fn request_init() {
    INIT_PENDING.store(true, Relaxed);
}

fn check(operation: &str, status: u32) -> bool {
    if status != 0 {
        defmt::warn!("OnOff {=str}: {=u32:#x}", operation, status);
    }
    status == 0
}

fn update_server(remaining_ms: u32, state: &[u8]) -> bool {
    check("update server", unsafe {
        sl_btmesh_generic_server_update(
            ELEMENT,
            SERVER,
            remaining_ms,
            ONOFF,
            state.len(),
            state.as_ptr(),
        )
    })
}

fn publish_server() {
    let status = unsafe { sl_btmesh_generic_server_publish(ELEMENT, SERVER, ONOFF) };
    if status != PUBLISH_NOT_CONFIGURED {
        check("publish server status", status);
    }
}

pub fn poll() {
    if INIT_PENDING.swap(false, Relaxed) {
        if check("init server", unsafe { sl_btmesh_generic_server_init() }) {
            SERVER_READY.store(update_server(0, &[PRESENT.load(Relaxed)]), Relaxed);
        }
        CLIENT_READY.store(
            check("init client", unsafe { sl_btmesh_generic_client_init() }),
            Relaxed,
        );
    }

    let due = free(|cs| {
        let mut transition = TRANSITION.borrow(cs).borrow_mut();
        if transition
            .as_ref()
            .is_some_and(|t| Instant::now() >= t.deadline)
        {
            transition.take()
        } else {
            None
        }
    });
    if let Some(transition) = due {
        PRESENT.store(transition.target, Relaxed);
        if update_server(0, &[transition.target]) {
            publish_server();
        }
    }
}

pub fn is_on() -> bool {
    PRESENT.load(Relaxed) != 0
}

pub fn publish(on: bool) {
    if !CLIENT_READY.load(Relaxed) {
        defmt::info!("OnOff button ignored: provision the node first");
        return;
    }
    let payload = [u8::from(on)];
    let tid = TID.fetch_add(1, Relaxed);
    // Unacknowledged Set works with both unicast and group publication.
    let status = unsafe {
        sl_btmesh_generic_client_publish(
            ELEMENT,
            CLIENT,
            tid,
            0,
            0,
            0,
            ONOFF,
            payload.len(),
            payload.as_ptr(),
        )
    };
    if status == PUBLISH_NOT_CONFIGURED {
        defmt::warn!("Bind an AppKey and configure the OnOff Client publication address");
    } else if check("publish Set", status) {
        defmt::info!("OnOff Set published: on={=bool} tid={=u8}", on, tid);
    }
}

/// Handle a public SDK Generic Server request event. The stack answers Get from its cache.
pub unsafe fn on_request(evt: *const sl_btmesh_msg_t) {
    if !SERVER_READY.load(Relaxed) {
        return;
    }
    let ptr = unsafe {
        (&raw const (*evt).data.evt_generic_server_client_request)
            .cast::<sl_btmesh_evt_generic_server_client_request_t>()
    };
    let request = unsafe { ptr.read_unaligned() };
    if request.elem_index != ELEMENT
        || request.model_id != SERVER
        || request.type_ != ONOFF
        || request.parameters.len != 1
    {
        return;
    }
    // The byte array is inline in the event, not part of the fixed-size header copy.
    let target = unsafe { (&raw const (*ptr).parameters.data).cast::<u8>().read() };
    if target > 1 {
        return;
    }
    let remaining = request
        .transition_ms
        .saturating_add(u32::from(request.delay_ms));
    let present = if remaining == 0 {
        PRESENT.store(target, Relaxed);
        target
    } else {
        PRESENT.load(Relaxed)
    };
    free(|cs| {
        TRANSITION
            .borrow(cs)
            .replace((remaining != 0).then(|| Transition {
                target,
                deadline: Instant::now() + Duration::from_millis(u64::from(remaining)),
            }));
    });

    let bytes = [present, target];
    let state = &bytes[..if remaining == 0 { 1 } else { 2 }];
    if !update_server(remaining, state) {
        return;
    }
    if request.flags & RESPONSE_REQUIRED != 0 {
        check("respond", unsafe {
            sl_btmesh_generic_server_respond(
                request.client_address,
                ELEMENT,
                SERVER,
                request.appkey_index,
                remaining,
                request.flags & NON_RELAYED,
                ONOFF,
                state.len(),
                state.as_ptr(),
            )
        });
    }
    publish_server();
    defmt::info!("OnOff Set received: on={=bool}", target != 0);
}
