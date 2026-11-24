#[allow(dead_code)]
mod common;

use common::Glb;
use serde_json::{json, Value};
use std::{collections::BTreeSet, error::Error, path::Path};

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args_os().skip(1);
    let path = args.next().ok_or("Usage: inspect_vrm <avatar.vrm>")?;
    if args.next().is_some() {
        return Err("Usage: inspect_vrm <avatar.vrm>".into());
    }
    let document = Glb::read(Path::new(&path))?.document;
    let vrm = &document["extensions"]["VRMC_vrm"];
    let version = vrm["specVersion"]
        .as_str()
        .ok_or("Missing VRM 1.0 extension")?;
    if version != "1.0" {
        return Err(format!("Expected VRM 1.0, found {version}").into());
    }

    let bones = vrm["humanoid"]["humanBones"]
        .as_object()
        .ok_or("Missing VRM humanoid bone map")?;
    let nodes = document["nodes"].as_array().ok_or("Missing glTF nodes")?;
    for required in [
        "hips",
        "spine",
        "head",
        "leftUpperArm",
        "leftLowerArm",
        "leftHand",
        "rightUpperArm",
        "rightLowerArm",
        "rightHand",
        "leftUpperLeg",
        "leftLowerLeg",
        "leftFoot",
        "rightUpperLeg",
        "rightLowerLeg",
        "rightFoot",
    ] {
        if !bones.contains_key(required) {
            return Err(format!("Missing required humanoid bone: {required}").into());
        }
    }
    let mut seen = BTreeSet::new();
    for (name, bone) in bones {
        let node = bone["node"]
            .as_u64()
            .filter(|index| *index < nodes.len() as u64)
            .ok_or_else(|| format!("Invalid glTF node for {name}"))?;
        if !seen.insert(node) {
            return Err(format!("Humanoid node {node} is assigned to multiple bones").into());
        }
    }

    let names = |value: &Value| {
        value
            .as_object()
            .into_iter()
            .flat_map(|object| object.keys().cloned())
            .collect::<Vec<_>>()
    };
    let report = json!({
        "vrm_version": version,
        "humanoid_bones": bones.len(),
        "preset_expressions": names(&vrm["expressions"]["preset"]),
        "custom_expressions": names(&vrm["expressions"]["custom"]),
        "springs": document["extensions"]["VRMC_springBone"]["springs"]
            .as_array().map_or(0, Vec::len),
    });
    println!("{}", serde_json::to_string_pretty(&report)?);
    Ok(())
}
