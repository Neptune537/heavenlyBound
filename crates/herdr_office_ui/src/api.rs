use serde_json::{json, Value};

pub fn sanitize_base_url(raw: &str) -> String {
    let trimmed = raw.trim().trim_end_matches('/');
    if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        trimmed.to_string()
    } else {
        String::new()
    }
}

pub async fn request_json(base: &str, path: &str, body: Option<&Value>) -> Result<Value, ApiError> {
    if base.is_empty() {
        return Err(ApiError {
            status: 0,
            data: Value::Null,
            message: "Herdr Office endpoint not configured".into(),
        });
    }
    let url = format!("{base}{path}");
    let response = if let Some(body) = body {
        gloo_net::http::Request::post(&url)
            .json(body)
            .map_err(|err| ApiError::net(err.to_string()))?
            .send()
            .await
    } else {
        gloo_net::http::Request::get(&url).send().await
    };
    let response = response.map_err(|err| ApiError::net(err.to_string()))?;
    let status = response.status();
    let text = response
        .text()
        .await
        .map_err(|err| ApiError::net(err.to_string()))?;
    let data = serde_json::from_str(&text).unwrap_or(Value::Null);
    if !(200..300).contains(&status) {
        let message = data
            .get("error")
            .and_then(Value::as_str)
            .unwrap_or("request failed")
            .to_string();
        return Err(ApiError {
            status,
            data,
            message,
        });
    }
    Ok(data)
}

pub fn game_task_body(op: &crate::patrol::PendingOp, telemetry: &crate::patrol::Telemetry) -> Value {
    json!({
        "agent_id": op.agent_id,
        "zone_id": op.zone_id,
        "zone_label": op.zone_label,
        "x": op.x,
        "z": op.z,
        "noted_issue": op.noted_issue,
        "preferred_key": op.preferred_key,
        "game_telemetry": {
            "fps": telemetry.fps,
            "dartAlt": telemetry.dart_alt,
            "wasmUnits": telemetry.wasm_units,
            "wasmBuildings": telemetry.wasm_buildings,
            "holodeckProgram": telemetry.holodeck_program,
        }
    })
}

#[derive(Clone, Debug)]
pub struct ApiError {
    pub status: u16,
    pub data: Value,
    pub message: String,
}

impl ApiError {
    fn net(message: String) -> Self {
        Self {
            status: 0,
            data: Value::Null,
            message,
        }
    }
}
