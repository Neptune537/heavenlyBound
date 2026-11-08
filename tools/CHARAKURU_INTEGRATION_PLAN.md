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
