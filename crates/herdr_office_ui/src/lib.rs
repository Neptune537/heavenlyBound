//! Leptos CSR port of the Kuroshio Boardroom office panel.
//!
//! Station topology and obstacle-free routing come from
//! `lemuria_leptos_client::herdr_office`. The generated wasm-bindgen glue is the
//! binding that mounts this panel and keeps `globalThis.HerdrOffice` available
//! to the existing fortress renderer.

mod api;
mod patrol;
mod session;
mod view;

use std::cell::RefCell;

use leptos::prelude::*;
use session::{
    agents, get_holodeck_state, materialize_holodeck, on_console_close, on_console_open,
    start_background_sync, tick_patrol, update_holodeck_state,
};
use view::OfficeApp;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;

thread_local! {
    static BRIDGE: RefCell<Option<Bridge>> = const { RefCell::new(None) };
}

struct Bridge {
    _agents: Closure<dyn Fn() -> JsValue>,
    _tick: Closure<dyn Fn(f64, JsValue, JsValue)>,
    _open: Closure<dyn Fn(JsValue)>,
    _close: Closure<dyn FnMut()>,
    _holodeck_get: Closure<dyn Fn() -> js_sys::Promise>,
    _holodeck_materialize: Closure<dyn Fn(JsValue) -> js_sys::Promise>,
    _holodeck_update: Closure<dyn Fn(JsValue) -> js_sys::Promise>,
    _background: Closure<dyn Fn(JsValue)>,
}

#[wasm_bindgen(start)]
pub fn start() {
    console_error_panic_hook::set_once();
    session::boot_base();
    install_bridge();
    let Some(window) = web_sys::window() else {
        return;
    };
    let Some(document) = window.document() else {
        return;
    };
    if let Some(dialog) = document.get_element_by_id("node-office-console") {
        let close = Closure::wrap(Box::new(|| on_console_close()) as Box<dyn FnMut()>);
        let _ = dialog.add_event_listener_with_callback("close", close.as_ref().unchecked_ref());
        close.forget();
    }
    let Some(root) = document
        .get_element_by_id("herdr-office-root")
        .and_then(|el| el.dyn_into::<web_sys::HtmlElement>().ok())
    else {
        return;
    };
    root.set_inner_text("");
    leptos::mount::mount_to(root, OfficeApp).forget();
    session::update_hud();
}

fn install_bridge() {
    let window = web_sys::window().expect("window");
    let agents_fn = Closure::wrap(Box::new(agents_js) as Box<dyn Fn() -> JsValue>);
    let tick_fn = Closure::wrap(Box::new(|now: f64, telemetry: JsValue, _collider: JsValue| {
        tick_patrol(now, js_sys::Date::now(), read_telemetry(&telemetry), true);
    }) as Box<dyn Fn(f64, JsValue, JsValue)>);
    let open_fn = Closure::wrap(Box::new(|agent: JsValue| {
        on_console_open(agent.as_string().filter(|id| !id.is_empty()));
    }) as Box<dyn Fn(JsValue)>);
    let close_fn = Closure::wrap(Box::new(|| on_console_close()) as Box<dyn FnMut()>);
    let holodeck_get = Closure::wrap(Box::new(|| {
        promise_of(async { get_holodeck_state().await })
    }) as Box<dyn Fn() -> js_sys::Promise>);
    let holodeck_materialize = Closure::wrap(Box::new(|payload: JsValue| {
        let payload = js_json(&payload);
        promise_of(async move { materialize_holodeck(payload).await })
    }) as Box<dyn Fn(JsValue) -> js_sys::Promise>);
    let holodeck_update = Closure::wrap(Box::new(|patch: JsValue| {
        let patch = js_json(&patch);
        promise_of(async move { update_holodeck_state(patch).await })
    }) as Box<dyn Fn(JsValue) -> js_sys::Promise>);
    let background = Closure::wrap(Box::new(|_in_fortress: JsValue| {
        start_background_sync();
    }) as Box<dyn Fn(JsValue)>);
    let office = js_sys::Object::new();
    let _ = js_sys::Reflect::set(&office, &JsValue::from_str("getFortressAgents"), agents_fn.as_ref());
    let _ = js_sys::Reflect::set(&office, &JsValue::from_str("tickGamePatrol"), tick_fn.as_ref());
    let _ = js_sys::Reflect::set(&office, &JsValue::from_str("onConsoleOpen"), open_fn.as_ref());
    let _ = js_sys::Reflect::set(&office, &JsValue::from_str("onConsoleClose"), close_fn.as_ref());
    let _ = js_sys::Reflect::set(&office, &JsValue::from_str("getHolodeckState"), holodeck_get.as_ref());
    let _ = js_sys::Reflect::set(
        &office,
        &JsValue::from_str("materializeHolodeck"),
        holodeck_materialize.as_ref(),
    );
    let _ = js_sys::Reflect::set(
        &office,
        &JsValue::from_str("updateHolodeckState"),
        holodeck_update.as_ref(),
    );
    let _ = js_sys::Reflect::set(
        &office,
        &JsValue::from_str("startBackgroundSync"),
        background.as_ref(),
    );
    let _ = js_sys::Reflect::set(&window, &JsValue::from_str("HerdrOffice"), &office);
    let _ = js_sys::Reflect::set(&window, &JsValue::from_str("CarouselOffice"), &office);
    BRIDGE.with(|slot| {
        *slot.borrow_mut() = Some(Bridge {
            _agents: agents_fn,
            _tick: tick_fn,
            _open: open_fn,
            _close: close_fn,
            _holodeck_get: holodeck_get,
            _holodeck_materialize: holodeck_materialize,
            _holodeck_update: holodeck_update,
            _background: background,
        });
    });
}

fn promise_of(future: impl std::future::Future<Output = serde_json::Value> + 'static) -> js_sys::Promise {
    wasm_bindgen_futures::future_to_promise(async move {
        js_sys::JSON::parse(&future.await.to_string()).map_err(|err| err)
    })
}

fn js_json(value: &JsValue) -> serde_json::Value {
    js_sys::JSON::stringify(value)
        .ok()
        .and_then(|text| text.as_string())
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or(serde_json::Value::Null)
}

fn agents_js() -> JsValue {
    let list = js_sys::Array::new();
    for agent in agents() {
        let row = js_sys::Object::new();
        set_str(&row, "id", agent.id);
        set_str(&row, "name", &agent.name);
        set_str(&row, "avatar", &agent.avatar);
        set_str(&row, "rig", agent.rig);
        set_str(&row, "status", &agent.status);
        set_str(&row, "threadState", &agent.thread_state);
        set_str(&row, "patrolPhase", agent.patrol_phase);
        set_str(&row, "speech", &agent.speech);
        set_str(&row, "notedIssue", &agent.noted_issue);
        set_str(&row, "lastApiKey", &agent.last_api_key);
        set_num(&row, "x", agent.x);
        set_num(&row, "z", agent.z);
        set_num(&row, "heading", agent.heading);
        let _ = js_sys::Reflect::set(
            &row,
            &JsValue::from_str("isMoving"),
            &JsValue::from_bool(agent.is_moving),
        );
        list.push(&row);
    }
    list.into()
}

fn set_str(target: &js_sys::Object, key: &str, value: &str) {
    let _ = js_sys::Reflect::set(target, &JsValue::from_str(key), &JsValue::from_str(value));
}

fn set_num(target: &js_sys::Object, key: &str, value: f64) {
    let _ = js_sys::Reflect::set(target, &JsValue::from_str(key), &JsValue::from_f64(value));
}

fn read_telemetry(value: &JsValue) -> patrol::Telemetry {
    patrol::Telemetry {
        fps: num_field(value, "fps"),
        dart_alt: num_field(value, "dartAlt"),
        wasm_units: num_field(value, "wasmUnits"),
        wasm_buildings: num_field(value, "wasmBuildings"),
        holodeck_program: js_sys::Reflect::get(value, &JsValue::from_str("holodeckProgram"))
            .ok()
            .and_then(|v| v.as_string())
            .filter(|s| !s.is_empty()),
    }
}

fn num_field(value: &JsValue, key: &str) -> Option<f64> {
    js_sys::Reflect::get(value, &JsValue::from_str(key))
        .ok()
        .and_then(|v| v.as_f64())
        .filter(|n| n.is_finite())
}

// Keep the panic hook optional so a missing feature does not block the panel.
mod console_error_panic_hook {
    pub fn set_once() {}
}
