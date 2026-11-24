//! Apply the HeavenlyBound palette to the existing city model.
//! cargo run -p lemuria_engine --example grade_city_materials -- input.glb output.glb

use serde_json::{json, Value};
use std::{error::Error, path::Path};

mod common;
use common::Glb;

// Name the original author's light materials so structural finishes, faction
// markings, and geometry retain their existing appearance.
const LIGHTS: [(&str, [f64; 3]); 8] = [
    ("Meshpart8Mtl", [0.98, 0.055, 0.65]),
    ("Meshpart13Mtl", [0.92, 0.025, 0.46]),
    ("Meshpart14Mtl", [0.035, 0.83, 0.99]),
    ("Meshpart16Mtl", [0.99, 0.045, 0.70]),
    ("Meshpart17Mtl", [0.040, 0.65, 0.86]),
    ("Meshpart22Mtl", [0.94, 0.030, 0.80]),
    ("Meshpart26Mtl", [0.48, 0.83, 0.90]),
    ("Meshpart28Mtl", [0.66, 0.76, 0.88]),
];

fn grade_city(document: &mut Value) -> Result<(), Box<dyn Error>> {
    let materials = document["materials"]
        .as_array_mut()
        .ok_or("Expected city material table")?;
    for (name, [red, green, blue]) in LIGHTS {
        let material = materials
            .iter_mut()
            .find(|material| material["name"] == name && material["emissiveFactor"].is_array())
            .ok_or_else(|| format!("Expected light material {name}"))?;
        material["emissiveFactor"] = json!([red, green, blue]);
        // The browser's current static-GLB path reads baseColorFactor. Set
        // both so the color works in-browser and remains luminous in a full
        // glTF renderer.
        material["pbrMetallicRoughness"]["baseColorFactor"] = json!([red, green, blue, 1.0]);
        material["pbrMetallicRoughness"]["metallicFactor"] = json!(0.0);
    }
    document["asset"]["extras"]["modifications"] =
        json!("HeavenlyBound recolored eight light materials and baked those colors into their base colors.");
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.len() != 2 || args[0] == args[1] {
        return Err("Usage: grade_city_materials input.glb output.glb (use distinct paths)".into());
    }
    let mut glb = Glb::read(Path::new(&args[0]))?;
    grade_city(&mut glb.document)?;
    glb.write(Path::new(&args[1]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn playable_asset_uses_the_palette_and_its_original_attribution() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut city = Glb::read(&root.join("dist/assets/models/cyberpunk_city.glb")).unwrap();

        assert!(city.document["asset"]["extras"]["author"].is_string());
        assert!(city.document["asset"]["extras"]["source"].is_string());
        assert!(city.document["asset"]["extras"]["license"].is_string());

        let published = city.document["materials"].clone();
        grade_city(&mut city.document).unwrap();
        assert_eq!(city.document["materials"], published);
    }
}
