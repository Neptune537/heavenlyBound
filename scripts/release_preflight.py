"""Repeatable source-only HeavenlyBound release preflight.

Run from any directory: python heavenlyBound/scripts/release_preflight.py
Use --browser when the local dist server is already running on port 8765.
"""
import argparse
import hashlib
import json
import subprocess
import sys
from datetime import datetime, timezone
from pathlib import Path

project = Path(__file__).resolve().parents[1]
tests = (
    'test_avatar_animation.cjs', 'test_glb_geometry.cjs', 'test_globe_camera.cjs',
    'test_atlantis_command.cjs', 'test_atlantis_dart.cjs',
    'test_atlantis_region.cjs', 'test_atlantis_dungeon.cjs',
)

def digest(path):
    sha = hashlib.sha256()
    with path.open('rb') as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b''):
            sha.update(chunk)
    return sha.hexdigest()

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--browser', action='store_true', help='run local headless route capture')
    parser.add_argument('--output', type=Path, default=project / 'docs/art-review/release-preflight.json')
    args = parser.parse_args()
    results = {}
    for name in tests:
        run = subprocess.run(['node', str(project / 'scripts' / name)], cwd=project,
                             text=True, capture_output=True, timeout=180)
        results[name] = {'passed': run.returncode == 0,
                         'output': (run.stdout + run.stderr).strip()[-1200:]}
    if args.browser:
        run = subprocess.run([sys.executable, str(project / 'scripts/capture_atlantis_route.py')],
                             cwd=project, text=True, capture_output=True, timeout=180)
        results['local_browser_route'] = {'passed': run.returncode == 0,
                                          'output': (run.stdout + run.stderr).strip()[-1600:]}
    avatar = project / 'dist/assets/models/originals/owned_humanoid_lod0.glb'
    client = project / 'dist/index.html'
    simulation = project / 'dist/lemuria_leptos_client.wasm'
    manifest = project / 'dist/assets/atlantis-region/manifest.json'
    region = json.loads(manifest.read_text(encoding='utf8'))
    assets = {'avatar_bytes': avatar.stat().st_size, 'avatar_sha256': digest(avatar),
              'client_sha256': digest(client), 'simulation_wasm_sha256': digest(simulation),
              'region_manifest_sha256': digest(manifest),
              'region_layers': len(region['layers']),
              'region_credit': region.get('imagery_credit', '')}
    checks = {'avatar_under_10mb': assets['avatar_bytes'] < 10_000_000,
              'region_has_three_lods': assets['region_layers'] == 3,
              'region_has_credit': bool(assets['region_credit'])}
    report = {'generated_utc': datetime.now(timezone.utc).isoformat(),
              'scope': 'local source and optional local browser only',
              'tests': results, 'assets': assets, 'checks': checks,
              'pending_acceptance': ['Android frame time and memory', 'Quest 3 frame time and input',
                                     'real two-account presence/chat', 'owner Node browser worker and stream',
                                     'hosted game deployment']}
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(report, indent=2) + '\n', encoding='utf8')
    print(args.output)
    print('Local preflight:', 'passed' if all(checks.values()) and all(
        test['passed'] for test in results.values()) else 'FAILED')
    return 0 if all(checks.values()) and all(test['passed'] for test in results.values()) else 1

if __name__ == '__main__':
    raise SystemExit(main())
