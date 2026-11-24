# Charakuru x Lemuria V2 & Studio MCP Integration Plan

This document maps out the bidirectional integration between **Charakuru (v1.1.0)**, **Lemuria V2 Kinematic Pipeline (Kimodo to Dual-Quaternion)**, and the **Studio MCP Harness**.

---

## 1. System Architecture

```mermaid
flowchart TD
    A["2D Character Art / Concept"] --> B["Charakuru 1.1.0 Workflow<br>(Three-Views + Tripo SmartMesh)"]
    B --> C["Blender + VRM Addon<br>(Bone Rigging, Spring Bones & MToon)"]
    C --> D["Exported VRM 1.0 Avatar"]
    
    subgraph "Bridge 1: Lemuria V2 Kinematics"
        D --> E["VRM Bone Retargeter<br>(Humanoid Bones to Kimodo/SMPL-X)"]
        E --> F["Kimodo Motion Diffusion / Procedural Clips"]
        F --> G["Dual-Quaternion Conversion<br>(Real Unit Quat + Dual Translation)"]
        G --> H["Lemuria Manifest (.lemanim.json / WebGL2 / WebGPU Zero-GC Buffer)"]
    end

    subgraph "Bridge 2: Studio MCP Harness Integration"
        I["Studio MCP Server (server.js)"] <--> J["blender_mcp_addon.py (Port 9988)"]
        J --> K["Charakuru Automated Blender Actions<br>(transfer_weights, expression_studio, spring_setup)"]
        I --> L["Agent Control Tools<br>(charakuru_execute_step, vrm_export, vrm_retarget)"]
    end
```

---

## 2. Integration Components

### A. Bridge 1: VRM to Lemuria V2 Dual-Quaternion (`vrm_to_lemuria.py`)
- **Location**: `crates/lemuria_engine/tools/` or `tools/kimodo_pipeline/`
- **Function**:
  1. Parses `.vrm` (glTF binary container + VRM extension chunks).
  2. Extracts Humanoid Bone hierarchy (`hips`, `spine`, `chest`, `neck`, `head`, arms, legs).
  3. Maps Kimodo motion clips (e.g., Tactical advance, Storefront greeting, Karman combat) directly to VRM rest pose.
  4. Encodes every keyframe into **Dual Quaternions** (`real` unit rotation + `dual` translation component) matching Lemuria V2's 16MB zero-GC frame allocator rules (zero candy-wrapper skinning defects).

### B. Bridge 2: Studio MCP Tool Expansion (`studio_mcp_harness`)
- **Location**: `c:\Users\blue-\projects\theater\studio_mcp_harness`
- **Function**:
  1. Add MCP tools in `server.js`:
     - `blender_charakuru_run_script`: Invokes Charakuru's automated Blender scripts (`scripts/transfer-weights.py`, `scripts/spring-setup.py`, `scripts/expression-studio.py`, `scripts/mtoon-export.py`).
     - `blender_vrm_export`: Executes non-interactive VRM 1.0 export directly via Blender headless or GUI session.
  2. Extends `blender_mcp_addon.py` with custom command dispatchers for Charakuru routines.

---

## 3. Directory Layout in Workspace

- `c:\Users\blue-\projects\heavenlyBound\tools\Charakuru`: Official repo clone & extracted v1.1.0 release package (`skills/`, `scripts/`, `donor/`, Node.js server).
- `c:\Users\blue-\projects\heavenlyBound\tools\kimodo_pipeline`: Contains `kimodo_to_lemuria.py` and the newly authored `vrm_to_lemuria.py`.
- `c:\Users\blue-\projects\theater\studio_mcp_harness`: Augmented to bridge Charakuru scripts over TCP port 9988.

## Workstation setup and current verification

- The official Charakuru v1.1.0 distribution was verified against the publisher’s SHA-256 and extracted as a standalone workstation tool under `/home/zero/projects/charakuru-kit/`. Its user service, `charakuru-local.service`, serves the app at `http://127.0.0.1:8766/`. The home page returned HTTP 200, and the listener was verified on loopback. The service is transient and can be started again from the extracted kit with `npm start`. [Official release](https://github.com/nanocle/Charakuru/releases/tag/v1.1.0)
- The workstation runs Blender 5.3.0. The official VRM extension is enabled, and Blender exposes both VRM import and export operators. [VRM extension](https://extensions.blender.org/add-ons/vrm/)
- The first end-to-end acceptance run still needs an authorized source illustration and a signed-in Tripo browser, or a creator-owned VRM export for the local retargeting path. Blender MCP and the Lemuria retargeting bridge remain to be validated with that input. The Windows Studio harness paths above describe the original design.

### VRM round-trip check · 2026-11-24

Blender 5.3 imported the official VRM 1.0 constraint sample and exported a new VRM. The Rust inspection reports matched, with 54 mapped humanoid bones, 18 preset expressions including blink and all five vowel shapes, and 22 springs. The check validates the container and humanoid node references and inventories expression and spring metadata. Visual deformation, spring response, and playback inside Lemuria remain unverified. [VRM sample and license](https://github.com/vrm-c/vrm-specification/tree/master/samples/VRM1_Constraint_Twist_Sample)

Run the local input check from HeavenlyBound.

```sh
cargo run --locked -p lemuria_engine --example inspect_vrm -- /path/to/avatar.vrm
```

Charakuru serves the local UI. No Blender MCP listener was observed on the planned local ports during this check. The existing experimental retargeter accepts prepared tracks, and the game still needs a verified VRM-to-animation handoff for creator-owned avatars. Live face tracking, audio-driven expression playback, and stream output are separate acceptance steps.

### Team 7 avatar authoring standard

Charakuru is the standard authoring workflow for the registered Team 7 roster. Boardroom’s [Agent Avatar Studio](http://127.0.0.1:8899/agent-avatars) holds the roster concepts and release checks. Use individual source sheets and VRM 1.0 exports with a humanoid rig, blink, and the five vowel shapes. Run the local Rust inspection and verify movement, expressions, and springs in Lemuria before replacing a deployed avatar. The team lineup is concept art.

Team 7 produced briefs for all 11 registered agents. Echo is the first rigging pilot on Blackboard card `bb_1795524825`. The approved workflow should be proven on the [individual Echo source sheet](../../charakuru-kit/team7/echo-source.png) before converting the rest of the roster. Production still needs a signed-in Tripo browser and a verified Blender MCP bridge.
