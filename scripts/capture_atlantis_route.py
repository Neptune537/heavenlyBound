"""Capture the local Atlantis route in headless Chrome for visual review.

Requires `pip install websocket-client` and an HTTP server for dist on port 8765.
"""
import base64
import argparse
import json
import shutil
import subprocess
import tempfile
import time
import urllib.request
from pathlib import Path

import websocket

ROOT = Path(__file__).resolve().parents[1]
CHROME = Path(r"C:\Program Files\Google\Chrome\Application\chrome.exe")
PORT = 9229
parser = argparse.ArgumentParser()
parser.add_argument('--trace-webgl', action='store_true', help='record the first WebGL error and its call stack')
parser.add_argument('--device-metrics', action='store_true', help='verify the opt-in device report in Chrome')
args = parser.parse_args()

WEBGL_TRACE = r"""
(() => {
  const originalGetContext = HTMLCanvasElement.prototype.getContext;
  HTMLCanvasElement.prototype.getContext = function(kind, ...options) {
    const gl = originalGetContext.call(this, kind, ...options);
    if (kind !== 'webgl2' || !gl || gl.__errorTraceInstalled) return gl;
    Object.defineProperty(gl, '__errorTraceInstalled', {value: true});
    const rawGetError = gl.getError.bind(gl);
    window.__webglErrorTrace = {first: null, checked: 0};
    let proto = Object.getPrototypeOf(gl);
    const names = new Set();
    while (proto && proto !== Object.prototype) {
      for (const name of Object.getOwnPropertyNames(proto)) names.add(name);
      proto = Object.getPrototypeOf(proto);
    }
    for (const name of names) {
      if (name === 'getError' || typeof gl[name] !== 'function') continue;
      const original = gl[name].bind(gl);
      try {
        Object.defineProperty(gl, name, {value: (...values) => {
          const result = original(...values);
          if (!window.__webglErrorTrace.first) {
            const code = rawGetError();
            window.__webglErrorTrace.checked++;
            if (code) {
              const program = gl.getParameter(gl.CURRENT_PROGRAM);
              gl.validateProgram(program);
              window.__webglErrorTrace.first = {
                code, method: name, arguments: values.map(v =>
                  typeof v === 'number' ? v : v?.constructor?.name || String(v)),
                stack: new Error().stack,
                programValid: gl.getProgramParameter(program, gl.VALIDATE_STATUS),
                programLog: gl.getProgramInfoLog(program),
                framebufferStatus: gl.checkFramebufferStatus(gl.FRAMEBUFFER),
                framebufferBound: !!gl.getParameter(gl.FRAMEBUFFER_BINDING),
                vertexArrayBound: !!gl.getParameter(gl.VERTEX_ARRAY_BINDING)
              };
            }
          }
          return result;
        }, configurable: true});
      } catch (_) {}
    }
    return gl;
  };
})();
"""


def endpoint():
    for _ in range(60):
        try:
            with urllib.request.urlopen(f"http://127.0.0.1:{PORT}/json", timeout=1) as response:
                pages = json.load(response)
            return next(page["webSocketDebuggerUrl"] for page in pages if page["type"] == "page")
        except (OSError, StopIteration):
            time.sleep(0.2)
    raise RuntimeError("Chrome debugging endpoint did not start")


def command(ws, method, params=None):
    command.counter += 1
    number = command.counter
    ws.send(json.dumps({"id": number, "method": method, "params": params or {}}))
    while True:
        response = json.loads(ws.recv())
        if response.get("id") == number:
            if "error" in response:
                raise RuntimeError(response["error"])
            return response.get("result", {})


command.counter = 0


def evaluate(ws, expression):
    result = command(ws, "Runtime.evaluate", {
        "expression": expression,
        "awaitPromise": True,
        "returnByValue": True,
    })
    if "exceptionDetails" in result:
        raise RuntimeError(result["exceptionDetails"])
    return result.get("result", {}).get("value")


def capture(ws, name):
    time.sleep(1.5)
    screenshot = command(ws, "Page.captureScreenshot", {"format": "png"})
    output_dir = ROOT / "docs" / "art-review"
    output_dir.mkdir(parents=True, exist_ok=True)
    output = output_dir / f"art-review-{name}.png"
    output.write_bytes(base64.b64decode(screenshot["data"]))
    print(output)


profile = Path(tempfile.mkdtemp(prefix="atlantis-chrome-"))
chrome = subprocess.Popen([
    str(CHROME), "--headless=new", "--disable-gpu-sandbox",
    "--remote-allow-origins=*", f"--remote-debugging-port={PORT}",
    f"--user-data-dir={profile}", "--window-size=1440,900",
    "--no-first-run", "--no-default-browser-check",
    "about:blank",
], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
try:
    ws = websocket.create_connection(endpoint(), timeout=30, origin="http://localhost")
    try:
        command(ws, "Page.enable")
        command(ws, "Runtime.enable")
        if args.trace_webgl:
            command(ws, "Page.addScriptToEvaluateOnNewDocument", {"source": WEBGL_TRACE})
        query = "?venue=atlantis&deviceMetrics=1" if args.device_metrics else "?venue=atlantis"
        command(ws, "Page.navigate", {"url": "http://127.0.0.1:8765/" + query})
        for _ in range(60):
            if evaluate(ws, "typeof enterAtlantis === 'function' && !!matchState"):
                break
            time.sleep(0.5)
        else:
            raise RuntimeError("Atlantis game did not initialize")
        evaluate(ws, "enterAtlantis()")
        for _ in range(90):
            if evaluate(ws, "atlantisGround && !!atlantisSurface"):
                break
            time.sleep(0.5)
        else:
            raise RuntimeError("Atlantis descent did not finish")
        if args.device_metrics:
            metrics = evaluate(ws, "window.HeavenlyBoundDeviceMetrics?.report() || null")
            print("Device metrics:", json.dumps(metrics, indent=2))
            if not metrics or metrics['overall']['count'] < 10 or metrics['overall']['p95Ms'] is None:
                raise RuntimeError("Device metrics report did not collect frame intervals")
            raise SystemExit(0)
        if args.trace_webgl:
            trace = evaluate(ws, "window.__webglErrorTrace || null")
            print(json.dumps(trace, indent=2))
            raise SystemExit(0 if trace and not trace.get('first') else 2)
        avatar = evaluate(ws, "({animated:!!meshes.seraphAvatar?.avatarAnimation, skinned:!!meshes.seraphAvatar?.skinnedAvatar, clips:meshes.seraphAvatar?.avatarAnimation?.clips || [], shaderLinked:gl.getProgramParameter(prog, gl.LINK_STATUS), helper:typeof AvatarAnimation, vertexTextureUnits:gl.getParameter(gl.MAX_VERTEX_TEXTURE_IMAGE_UNITS), glError:gl.getError(), mesh:!!meshes.seraphAvatar})")
        print("Avatar render:", avatar)
        if not avatar["animated"] or not avatar["shaderLinked"] or "Walk" not in avatar["clips"]:
            raise RuntimeError("Animated avatar render path did not initialize")
        limb_motion = evaluate(ws, "(() => { const a=meshes.seraphAvatar.avatarAnimation; const i=a.nodeNames.findIndex(n=>n==='LeftUpLeg'||n==='thigh.L'); if(i<0)return 0; a.update('standing',1000); const still=a.nodeMatrix(i); a.update('Run',1200); a.update('Run',1600); const walk=a.nodeMatrix(i); return Math.max(...walk.map((v,j)=>Math.abs(v-still[j]))); })()")
        print("Left thigh/shin track delta:", limb_motion)
        if limb_motion < 0.001:
            raise RuntimeError("Walk clip did not move the leg hierarchy")
        if avatar['skinned']:
            skin_motion = evaluate(ws, "(() => { const a=meshes.seraphAvatar.avatarAnimation; const j=a.skinJointNames.findIndex(n=>n==='LeftUpLeg'); if(j<0)return 0; const i=a.nodeNames.length+j; a.update('standing',1000); const still=a.nodeMatrix(i); a.update('Run',1200); a.update('Run',1600); const moving=a.nodeMatrix(i); return Math.max(...moving.map((v,k)=>Math.abs(v-still[k]))); })()")
            print('Skin joint transform delta:', skin_motion)
            if skin_motion < 0.001:
                raise RuntimeError("Skinned avatar joint palette did not move")
        animation_error = evaluate(ws, "(() => { for(let i=0;i<8&&gl.getError()!==gl.NO_ERROR;i++); meshes.seraphAvatar.avatarAnimation.update('Run',1700); return gl.getError(); })()")
        print("Animation texture update GL error:", animation_error)
        if animation_error:
            raise RuntimeError("Animated avatar texture update failed")
        capture(ws, "ground")
        evaluate(ws, "footmanPos.x=0; footmanPos.z=10; footmanPos.y=terrainHeight(0,10); footmanHeading=Math.PI; atlantisCameraYaw=Math.PI; true")
        capture(ws, "path")
        evaluate(ws, "footmanPos.x=0; footmanPos.z=-28; footmanPos.y=terrainHeight(0,-28); footmanHeading=Math.PI; atlantisCameraYaw=Math.PI; true")
        capture(ws, "interior")
        office = evaluate(ws, "(() => { footmanPos.x=-9; footmanPos.z=-31; interactAtlantisFortress(); return {open:document.getElementById('node-office-console').open,status:document.getElementById('node-office-status').textContent}; })()")
        if not office['open'] or 'browser ready' in office['status'].lower():
            raise RuntimeError('Office browser panel must open without claiming an unverified connection')
        capture(ws, "office-console")
        evaluate(ws, "document.getElementById('node-office-console').close(); true")
        evaluate(ws, "footmanPos.x=20; footmanPos.z=29; footmanPos.y=terrainHeight(20,29); footmanHeading=Math.PI; atlantisCameraYaw=Math.PI; true")
        capture(ws, "hangar")
        evaluate(ws, "keysDown['w']=true; true")
        capture(ws, "walk")
        evaluate(ws, "keysDown['w']=false; true")
        evaluate(ws, "atlantisDungeonFloor=1; footmanPos.x=0; footmanPos.z=-80; footmanPos.y=terrainHeight(0,-80); footmanHeading=Math.PI; atlantisCameraYaw=Math.PI; true")
        capture(ws, "dungeon")
    finally:
        ws.close()
finally:
    chrome.terminate()
    try:
        chrome.wait(timeout=5)
    except subprocess.TimeoutExpired:
        chrome.kill()
    try:
        shutil.rmtree(profile)
    except OSError:
        pass  # Chrome may leave a short-lived helper holding a profile file.
