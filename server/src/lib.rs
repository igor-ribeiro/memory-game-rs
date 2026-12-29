//! The way in from JavaScript: JSON text in, JSON text out.

use rules::online::{Action, Outcome, Seat, SeatEvent, State, MAX_PLAYERS, VERSION};
use serde::Deserialize;
use serde_json::{json, Value};

#[derive(Deserialize)]
#[serde(tag = "fn", rename_all = "camelCase")]
enum Call {
    Config,
    Create,
    InLobby {
        state: State,
    },
    Players {
        state: State,
    },
    ReadAction {
        raw: Value,
    },
    Act {
        state: State,
        action: Action,
        from: Seat,
        now: i64,
        seed: [u8; 32],
    },
    Seat {
        state: State,
        event: SeatEvent,
    },
    WakeAt {
        state: State,
    },
    Wake {
        state: State,
        now: i64,
    },
    View {
        state: State,
        to: Seat,
    },
}

/// `null` from `act` or `seat` means nothing happened.
fn answer(input: &[u8]) -> Value {
    let outcome = |outcome| match outcome {
        Outcome::Next(state) => json!(state),
        Outcome::Refused(reason) => json!({ "refused": reason }),
        Outcome::Ignored => Value::Null,
    };
    match serde_json::from_slice(input).expect("the adapter sends valid calls") {
        Call::Config => json!({ "version": VERSION, "maxSeats": MAX_PLAYERS }),
        Call::Create => json!(State::new()),
        Call::InLobby { state } => json!(state.in_lobby()),
        Call::Players { state } => state
            .players()
            .iter()
            .map(|p| json!({ "id": p.id, "away": p.away }))
            .collect(),
        Call::ReadAction { raw } => json!(serde_json::from_value::<Action>(raw).ok()),
        Call::Act {
            state,
            action,
            from,
            now,
            seed,
        } => outcome(state.act(action, &from, now, seed)),
        Call::Seat { state, event } => outcome(state.seat(event)),
        Call::WakeAt { state } => json!(state.wake_at()),
        Call::Wake { state, now } => json!(state.wake(now)),
        Call::View { state, to } => json!(state.view(&to)),
    }
}

#[no_mangle]
pub extern "C" fn alloc(len: usize) -> *mut u8 {
    Box::into_raw(vec![0u8; len].into_boxed_slice()) as *mut u8
}

/// # Safety
/// `ptr` and `len` must be from `alloc`, or from an answer of `call`.
#[no_mangle]
pub unsafe extern "C" fn release(ptr: *mut u8, len: usize) {
    drop(Box::from_raw(std::ptr::slice_from_raw_parts_mut(ptr, len)));
}

/// Takes the input's memory. The answer: its address in the high half, its length in the low.
///
/// # Safety
/// `ptr` and `len` must be from `alloc`.
#[no_mangle]
pub unsafe extern "C" fn call(ptr: *mut u8, len: usize) -> u64 {
    let input = Box::from_raw(std::ptr::slice_from_raw_parts_mut(ptr, len));
    let output = answer(&input).to_string().into_bytes().into_boxed_slice();
    let len = output.len() as u64;
    (Box::into_raw(output) as *mut u8 as u64) << 32 | len
}
