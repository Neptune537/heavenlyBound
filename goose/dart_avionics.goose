// HeavenlyBound Flying Dart Cockpit Envelope & Avionics Verifier
// Zero-GC deterministic flight envelope & forward canopy sightline audit in Goose

struct DartCanopyEnvelope {
    eye_local_y: f64,
    eye_local_z: f64,
    nose_deck_max_y: f64,
    glare_shield_y: f64,
    apillar_abs_x: f64,
    windshield_clear_m: f64
}

fn evaluate_canopy_envelope() -> DartCanopyEnvelope {
    var eye_y = 1.35;
    var nose_max_y = 0.76;
    var glare_y = 1.09;
    return DartCanopyEnvelope {
        eye_local_y: eye_y,
        eye_local_z: -1.55,
        nose_deck_max_y: nose_max_y,
        glare_shield_y: glare_y,
        apillar_abs_x: 0.72,
        windshield_clear_m: eye_y - nose_max_y
    };
}

fn main() {
    var env = evaluate_canopy_envelope();
    var speed_mps = 14.0;
    var knots = speed_mps * 1.94384;
    var mach = speed_mps / 343.0;
    var sight_ok = env.eye_local_y > env.glare_shield_y
        && env.nose_deck_max_y <= 0.76
        && env.windshield_clear_m >= 0.50
        && env.apillar_abs_x >= 0.65;
    print("{\"cockpit_eye_y\":", env.eye_local_y, ",\"nose_max_y\":", env.nose_deck_max_y,
          ",\"sight_clearance_m\":", env.windshield_clear_m, ",\"knots\":", knots,
          ",\"mach\":", mach, ",\"passed\":", if sight_ok { "true" } else { "false" }, "}");
}
