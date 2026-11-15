#!/usr/bin/env python3
"""AAA-Pipeline Verification Test for Kimodo + SimReady Locomotion & Combat Clips."""

import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

PIPELINE_DIR = Path(__file__).resolve().parent


class TestAaaPipeline(unittest.TestCase):
    def test_kimodo_locomotion_and_combat_clips(self):
        """Verify kimodo_to_lemuria.py generates valid dual-quaternion locomotion & combat clips."""
        cases = [
            ("Julian Mech heavy assault advance", "julian_mech", 1.0),
            ("Infantry hero combat rifle strike", "infantry_hero", 1.0),
        ]
        with tempfile.TemporaryDirectory() as tmpdir:
            for prompt, rig, duration in cases:
                out_path = Path(tmpdir) / f"{rig}.lemanim.json"
                res = subprocess.run(
                    [
                        sys.executable,
                        str(PIPELINE_DIR / "kimodo_to_lemuria.py"),
                        "--prompt",
                        prompt,
                        "--duration",
                        str(duration),
                        "--target-rig",
                        rig,
                        "--output",
                        str(out_path),
                    ],
                    capture_output=True,
                    text=True,
                    check=True,
                )
                self.assertTrue(out_path.exists(), f"Missing output for {rig}: {res.stdout}")
                data = json.loads(out_path.read_text(encoding="utf-8"))
                self.assertIn("keyframes", data)
                self.assertGreater(len(data["keyframes"]), 0)
                first_kf = data["keyframes"][0]
                self.assertIn("bones", first_kf)
                pelvis = first_kf["bones"]["pelvis"]
                self.assertEqual(len(pelvis["real"]), 4)
                self.assertEqual(len(pelvis["dual"]), 4)

    def test_simready_default_character_profile(self):
        """Verify simready_asset_tool.py generates a valid SimReady character profile."""
        with tempfile.TemporaryDirectory() as tmpdir:
            out_path = Path(tmpdir) / "simready_default_character.json"
            res = subprocess.run(
                [
                    sys.executable,
                    str(PIPELINE_DIR / "simready_asset_tool.py"),
                    "--create-default-character",
                    "--output",
                    str(out_path),
                ],
                capture_output=True,
                text=True,
                check=True,
            )
            self.assertTrue(out_path.exists(), f"Missing SimReady output: {res.stdout}")
            data = json.loads(out_path.read_text(encoding="utf-8"))
            self.assertIsInstance(data, dict)
            self.assertTrue(len(data) > 0)


if __name__ == "__main__":
    unittest.main()
