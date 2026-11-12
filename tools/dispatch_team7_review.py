import urllib.request
import json
from pathlib import Path

def send_review():
    env_path = Path(r"c:\Users\blue-\projects\charter\.env")
    webhook_url = None
    if env_path.exists():
        with open(env_path, "r", encoding="utf-8") as f:
            for line in f:
                if line.startswith("DISCORD_WEBHOOK_URL="):
                    webhook_url = line.split("=", 1)[1].strip()
                    break

    if not webhook_url:
        print("[ERROR] DISCORD_WEBHOOK_URL not found in charter/.env")
        return

    payload = {
        "content": "",
        "embeds": [
            {
                "title": "🔱 Team 7 Executive Review: In-Game Cinematic & Graphics Quality Mandate",
                "description": (
                    "**Benchmark Analyzed**: `create_a_game_trailer_11fcfc11.mp4`\n\n"
                    "The Triad (**Triton**, **Ursula**, **Sebastian**) has completed an architectural review "
                    "of the target gameplay visuals. Below is the multi-tier engineering directive for visual fidelity, "
                    "Ursula cinematic toolchain integration, and WebGL2/WebGPU in-engine parity."
                ),
                "color": 13787,
                "fields": [
                    {
                        "name": "1. 🎯 Boots-on-the-Ground Tactical FPS (Modern Warfare Parity)",
                        "value": (
                            "• PBR weapon viewmodel with anodized receivers, holographic reflex reticle, and ADS lerp.\n"
                            "• Spring-mass procedural recoil with angular muzzle climb and casing ejections.\n"
                            "• High-fidelity explosion VFX: volumetric dust plumes, shockwave rings, and ground scorch decals."
                        ),
                        "inline": False
                    },
                    {
                        "name": "2. ✈️ C&C Air Superiority & Stealth Bomber Carpet Strikes",
                        "value": (
                            "• Deployable B-2 Spirit stealth bombers executing multi-ordnance carpet bomb runs.\n"
                            "• Real-time radial shockwaves with camera trauma shake and particle blast waves.\n"
                            "• Atmospheric thermal vapor trails during supersonic frontline low-altitude passes."
                        ),
                        "inline": False
                    },
                    {
                        "name": "3. 🛠️ Vehicle Assembly Runway & Customization Bay",
                        "value": (
                            "• Interactive runway apron with holographic green collision envelopes.\n"
                            "• Modular hardpoint snapping for swept wings, scramjet engines, and tactical ordnance.\n"
                            "• Aerodynamic center-of-lift and center-of-mass telemetry overlay."
                        ),
                        "inline": False
                    },
                    {
                        "name": "4. 🐙 Ursula Automated In-Game Cinematic Generation Suite",
                        "value": (
                            "• Ingests game-ready 3D models (`sentinel_robot.glb`, `nautilus_dart.json`, `kuroshio_titan.json`) to render broadcast-grade 1080p/4K cinematic video trailers.\n"
                            "• Autonomous director camera splines (sweeping crane, orbital tracking, dynamic chase cam).\n"
                            "• Dual-Quaternion kinematic skinning without candy-wrapper volume collapse."
                        ),
                        "inline": False
                    }
                ],
                "footer": {
                    "text": "Club Slipstream • Team 7 / Leviathan (Triton • Ursula • Sebastian) • Lemuria V2"
                }
            }
        ]
    }

    req = urllib.request.Request(
        webhook_url,
        data=json.dumps(payload).encode("utf-8"),
        headers={"Content-Type": "application/json", "User-Agent": "Team7-Leviathan/2.0"}
    )

    try:
        with urllib.request.urlopen(req) as resp:
            print(f"[SUCCESS] Team 7 review dispatched to Discord. HTTP Status: {resp.status}")
    except Exception as e:
        print(f"[ERROR] Failed to send Discord webhook: {e}")

if __name__ == "__main__":
    send_review()
