//! Server-rendered navigation log for the vehicle controls.

use axum::{
    extract::Form,
    http::{header, HeaderMap, HeaderValue, StatusCode},
    response::{Html, IntoResponse, Response},
};
use serde::{Deserialize, Serialize};
use std::fmt::Write;

const COOKIE: &str = "hb_flight_log";
const MAX_PINS: usize = 8;
const COOKIE_AGE: u32 = 31_536_000;

#[derive(Clone, Deserialize, Serialize)]
struct Pin {
    id: uuid::Uuid,
    name: String,
    latitude: f64,
    longitude: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    altitude: Option<f64>,
    note: String,
}

#[derive(Deserialize)]
pub struct PinForm {
    name: String,
    latitude: f64,
    longitude: f64,
    #[serde(default)]
    altitude: String,
    #[serde(default)]
    note: String,
}

#[derive(Deserialize)]
pub struct RemoveForm {
    id: uuid::Uuid,
}

impl PinForm {
    fn into_pin(self) -> Option<Pin> {
        let name = self.name.trim();
        let note = self.note.trim();
        let altitude = if self.altitude.trim().is_empty() {
            None
        } else {
            Some(self.altitude.trim().parse::<f64>().ok()?)
        };
        if name.is_empty()
            || name.len() > 36
            || note.len() > 76
            || name.chars().chain(note.chars()).any(char::is_control)
            || !(-90.0..=90.0).contains(&self.latitude)
            || !(-180.0..=180.0).contains(&self.longitude)
            || altitude.is_some_and(|metres| !(-15_000.0..=50_000_000.0).contains(&metres))
        {
            return None;
        }
        Some(Pin {
            id: uuid::Uuid::new_v4(),
            name: name.into(),
            latitude: (self.latitude * 1_000_000.).round() / 1_000_000.,
            longitude: (self.longitude * 1_000_000.).round() / 1_000_000.,
            altitude,
            note: note.into(),
        })
    }
}

fn read_pins(headers: &HeaderMap) -> Vec<Pin> {
    let Some(raw) = headers
        .get(header::COOKIE)
        .and_then(|value| value.to_str().ok())
    else {
        return Vec::new();
    };
    let Some(value) = raw.split(';').find_map(|cookie| {
        let (name, value) = cookie.trim().split_once('=')?;
        (name == COOKIE).then_some(value)
    }) else {
        return Vec::new();
    };
    if value.len() > 3800 || !value.is_ascii() || value.len() % 2 != 0 {
        return Vec::new();
    }
    let bytes: Option<Vec<u8>> = (0..value.len())
        .step_by(2)
        .map(|index| u8::from_str_radix(&value[index..index + 2], 16).ok())
        .collect();
    let pins: Option<Vec<Pin>> = bytes.and_then(|bytes| serde_json::from_slice(&bytes).ok());
    pins.unwrap_or_default()
        .into_iter()
        .take(MAX_PINS)
        .filter(|pin| {
            !pin.name.is_empty()
                && pin.name.len() <= 36
                && pin.note.len() <= 76
                && (-90.0..=90.0).contains(&pin.latitude)
                && (-180.0..=180.0).contains(&pin.longitude)
        })
        .collect()
}

fn escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn page(pins: &[Pin], feedback: &str) -> Response {
    let mut html = String::from(
        r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Dart destinations and findings</title>
<style>
:root {
    color-scheme: dark;
    --text: #e7f9ff;
    --muted: #b3cfda;
    --cyan: #8ef0ff;
    --fuchsia: #ff9bdc;
    --line: #4a7d8c;
    --panel: #0b2232;
}
*, *::before, *::after { box-sizing: border-box; }
body {
    margin: 0;
    min-height: 100vh;
    padding: clamp(.75rem, 4vw, 1.25rem);
    background: radial-gradient(ellipse at top right, #164258, transparent 70%),
                linear-gradient(#0b2030, #081621 32rem);
    color: var(--text);
    font: 1rem/1.5 system-ui, sans-serif;
}
main { max-width: 40rem; margin-inline: auto; }
header { padding-bottom: .75rem; border-bottom: 1px solid var(--line); }
h1, h2 { margin: 0; line-height: 1.25; }
h1 { font-size: clamp(1.25rem, 6vw, 1.65rem); letter-spacing: -.02em; }
h2 { font-size: 1rem; color: var(--cyan); }
section { margin-top: 1.25rem; }
p { margin: .4rem 0 0; }
a { color: var(--cyan); text-underline-offset: .18em; }
a:hover { color: var(--fuchsia); }
:focus-visible { outline: 2px solid var(--fuchsia); outline-offset: 3px; }
.entries {
    margin: .6rem 0 0;
    padding-inline-start: 0;
    list-style: none;
    display: grid;
    gap: .4rem;
}
.entries li, .save-form {
    border: 1px solid var(--line);
    border-radius: .65rem;
    background: var(--panel);
}
.entries li { padding: .55rem .75rem; overflow-wrap: anywhere; }
.entries p, .muted { color: var(--muted); }
.finding-header { display: flex; align-items: start; flex-wrap: wrap; gap: .4rem .75rem; }
.finding-info { flex: 1 1 12rem; min-width: 0; }
.finding-info strong, .coords { display: block; }
.coords { font-family: ui-monospace, monospace; }
.feedback, .empty { padding: .55rem .75rem; border-inline-start: 2px solid var(--line); }
.feedback { border-color: var(--cyan); background: var(--panel); }
.save-form { display: grid; gap: .65rem; padding: .75rem; margin-top: .6rem; }
.coordinates { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: .65rem; }
label { display: grid; gap: .25rem; min-width: 0; }
input, button { font: inherit; max-width: 100%; }
input:not([type=hidden]) {
    width: 100%;
    min-height: 2.5rem;
    border: 1px solid var(--line);
    border-radius: .4rem;
    padding: .35rem .5rem;
    color: var(--text);
    background: #081923;
}
button {
    min-height: 2.5rem;
    border: 1px solid transparent;
    border-radius: .45rem;
    padding: .35rem .7rem;
    color: #041720;
    background: var(--cyan);
    cursor: pointer;
    font-weight: 650;
}
button:hover { border-color: var(--fuchsia); }
.save-form > button { justify-self: start; }
.remove button { border-color: var(--line); color: var(--fuchsia); background: transparent; }
@media (max-width: 20rem) { .coordinates { grid-template-columns: 1fr; } }
</style>
</head>
<body>
<main>
<header><h1>Dart destinations and findings</h1></header>
<section aria-labelledby="destination-directory">
<h2 id="destination-directory">Destination directory</h2>
<ul class="entries" role="list">
<li><strong>Atlantis flight pad</strong><p>Use Return to pad beside this panel.</p></li>
<li><strong>Houston Medical District</strong><p>Recovery destination. <a href="https://www.google.com/maps/search/?api=1&amp;query=Texas+Medical+Center+Houston" target="_blank" rel="noopener noreferrer">View district on map</a>.</p></li>
<li><strong>Atlantis dungeon entrance</strong><p><a href="/?venue=atlantis" target="_blank" rel="noopener">Preview Atlantis</a>. Land at the fortress and follow the central hall north.</p></li>
<li><strong>Underwater castles</strong><p>Save the surveyed coordinates for your approach below.</p></li>
<li><strong>Sky castles</strong><p>Save the surveyed coordinates for your approach below.</p></li>
</ul>
</section>
<section aria-labelledby="saved-findings">
<h2 id="saved-findings">Saved findings</h2>
<p class="muted">Saved in this browser. Map links open separately from the flight. Saved coordinates are findings; they do not steer the Dart yet.</p>"#,
    );
    if !feedback.is_empty() {
        write!(
            html,
            "<p class=\"feedback\" role=\"status\">{}</p>",
            escape(feedback)
        )
        .unwrap();
    }
    if pins.is_empty() {
        html.push_str("<p class=\"empty muted\">No locations saved yet.</p>");
    } else {
        html.push_str("<ul class=\"entries\" role=\"list\">");
        for pin in pins {
            let lat = pin.latitude;
            let lon = pin.longitude;
            let name = escape(&pin.name);
            write!(html, r#"<li><div class="finding-header"><div class="finding-info"><strong>{name}</strong><a class="coords" href="https://www.google.com/maps/search/?api=1&amp;query={lat:.6}%2C{lon:.6}" target="_blank" rel="noopener noreferrer" aria-label="Map for {name} at {lat:.6}, {lon:.6}">{lat:.6}, {lon:.6}</a></div><form class="remove" method="post" action="/flight-log/remove"><input type="hidden" name="id" value="{}"><button type="submit" aria-label="Remove {name}">Remove</button></form></div>"#,
                pin.id).unwrap();
            if let Some(altitude) = pin.altitude {
                write!(html, "<p>Altitude or depth: {altitude:.1} m</p>").unwrap();
            }
            if !pin.note.is_empty() {
                write!(html, "<p>{}</p>", escape(&pin.note)).unwrap();
            }
            html.push_str("</li>");
        }
        html.push_str("</ul>");
    }
    html.push_str("</section>");
    if pins.len() < MAX_PINS {
        html.push_str(r#"<section aria-labelledby="save-coordinates">
<h2 id="save-coordinates">Save coordinates</h2>
<form class="save-form" method="post" action="/flight-log">
<label>Name <input name="name" maxlength="36" required></label>
<div class="coordinates">
<label>Latitude <input name="latitude" type="number" min="-90" max="90" step="any" required></label>
<label>Longitude <input name="longitude" type="number" min="-180" max="180" step="any" required></label>
</div>
<label>Altitude or depth, metres <input name="altitude" type="number" min="-15000" max="50000000" step="any"></label>
<label>Finding <input name="note" maxlength="76"></label>
<button type="submit">Save location</button>
</form>
</section>"#);
    } else {
        html.push_str("<p class=\"muted\">Remove a location to make space for another.</p>");
    }
    html.push_str("</main></body></html>");
    let mut response = Html(html).into_response();
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}

pub async fn show(headers: HeaderMap) -> Response {
    page(&read_pins(&headers), "")
}

fn cross_site(headers: &HeaderMap) -> bool {
    headers
        .get("sec-fetch-site")
        .is_some_and(|site| site == "cross-site")
}

fn save(headers: &HeaderMap, pins: &[Pin], feedback: &str) -> Response {
    let encoded = serde_json::to_vec(pins).expect("validated pins serialize");
    let mut cookie = format!("{COOKIE}=");
    for byte in encoded {
        write!(cookie, "{byte:02x}").unwrap();
    }
    // Hosted requests arrive through Cloudflare. Loopback development stays usable.
    let secure = headers
        .get(header::HOST)
        .and_then(|header| header.to_str().ok())
        .map(|host| host.split(':').next().unwrap_or(host))
        .is_none_or(|host| !matches!(host, "localhost" | "127.0.0.1"));
    write!(
        cookie,
        "; Path=/flight-log; HttpOnly; SameSite=Strict; Max-Age={COOKIE_AGE}{}",
        if secure { "; Secure" } else { "" }
    )
    .unwrap();
    if cookie.len() > 3900 {
        return (
            StatusCode::BAD_REQUEST,
            page(
                &read_pins(headers),
                "The flight log has reached its storage limit. Try a shorter note.",
            ),
        )
            .into_response();
    }
    let mut response = page(pins, feedback);
    response.headers_mut().insert(
        header::SET_COOKIE,
        HeaderValue::from_str(&cookie).expect("ASCII cookie"),
    );
    response
}

pub async fn add(headers: HeaderMap, Form(form): Form<PinForm>) -> Response {
    if cross_site(&headers) {
        return StatusCode::FORBIDDEN.into_response();
    }
    let mut pins = read_pins(&headers);
    match form.into_pin().filter(|_| pins.len() < MAX_PINS) {
        Some(pin) => pins.push(pin),
        None => {
            return (
                StatusCode::BAD_REQUEST,
                page(&pins, "Check the coordinates, name, and available slots."),
            )
                .into_response()
        }
    }
    save(&headers, &pins, "Location saved.")
}

pub async fn remove(headers: HeaderMap, Form(form): Form<RemoveForm>) -> Response {
    if cross_site(&headers) {
        return StatusCode::FORBIDDEN.into_response();
    }
    let mut pins = read_pins(&headers);
    pins.retain(|pin| pin.id != form.id);
    save(&headers, &pins, "Location removed.")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_coordinates_and_round_trips_a_private_saved_pin() {
        let form = PinForm {
            name: "<keep>".into(),
            latitude: 29.700012345,
            longitude: -95.4,
            altitude: "-18".into(),
            note: "& gate".into(),
        };
        let pin = form.into_pin().unwrap();
        assert_eq!(pin.latitude, 29.700012);
        assert_eq!(pin.altitude, Some(-18.));
        assert!(PinForm {
            name: "Invalid".into(),
            latitude: 91.,
            longitude: 0.,
            altitude: String::new(),
            note: String::new()
        }
        .into_pin()
        .is_none());
        let mut headers = HeaderMap::new();
        let response = save(&headers, &[pin], "saved");
        let cookie = response.headers()[header::SET_COOKIE].to_str().unwrap();
        assert!(cookie.contains("Secure"));
        assert!(cookie.contains("HttpOnly"));
        headers.insert(
            header::COOKIE,
            HeaderValue::from_str(cookie.split(';').next().unwrap()).unwrap(),
        );
        assert_eq!(read_pins(&headers)[0].note, "& gate");
        assert_eq!(escape("<keep>"), "&lt;keep&gt;");
    }

    #[tokio::test]
    async fn gives_pin_controls_context_and_escapes_accessible_names() {
        let pin = PinForm {
            name: "Reef \"A\" <gate>".into(),
            latitude: 29.7,
            longitude: -95.4,
            altitude: String::new(),
            note: String::new(),
        }
        .into_pin()
        .unwrap();
        let response = page(&[pin], "Location saved.");
        let body = axum::body::to_bytes(response.into_body(), 20_000)
            .await
            .unwrap();
        let html = std::str::from_utf8(&body).unwrap();
        assert!(html.contains(r#"aria-label="Remove Reef &quot;A&quot; &lt;gate&gt;""#));
        assert!(html.contains(
            r#"aria-label="Map for Reef &quot;A&quot; &lt;gate&gt; at 29.700000, -95.400000""#
        ));
        assert!(html.contains(r#"role="status">Location saved."#));
    }
}
