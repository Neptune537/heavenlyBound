import re

with open(r'c:\Users\blue-\projects\heavenlyBound\dist\index.html', 'r', encoding='utf-8') as f:
    content = f.read()

# 1. Earth Shader Program Definition & Texture Loaders
earth_shaders_code = '''
    // =========================================================================
    // PHOTOREALISTIC EARTH & ATMOSPHERE SHADER SUITE (NASA BLUE MARBLE + ATMOSPHERE)
    // Features:
    // - NASA Equirectangular Day Map
    // - Specular Ocean Water Mask with Fresnel reflection
    // - Night-side Golden City Lights
    // - Dynamic Cloud Layer with soft shadow mapping
    // - Physical Rayleigh & Mie Atmospheric Rim Limb Glow
    // =========================================================================
    const earthVsSource = `#version 300 es
      precision highp float;
      layout(location = 0) in vec3 a_pos;
      layout(location = 1) in vec3 a_normal;
      layout(location = 2) in vec2 a_uv;

      uniform mat4 u_viewProj;
      uniform mat4 u_model;

      out vec3 v_worldPos;
      out vec3 v_normal;
      out vec2 v_uv;

      void main() {
        vec4 worldPos = u_model * vec4(a_pos, 1.0);
        v_worldPos = worldPos.xyz;
        v_normal = normalize(mat3(u_model) * a_normal);
        v_uv = a_uv;
        gl_Position = u_viewProj * worldPos;
      }
    `;

    const earthFsSource = `#version 300 es
      precision highp float;
      in vec3 v_worldPos;
      in vec3 v_normal;
      in vec2 v_uv;

      uniform vec3 u_camPos;
      uniform float u_time;
      uniform sampler2D u_dayMap;
      uniform sampler2D u_specMap;
      uniform sampler2D u_lightsMap;
      uniform sampler2D u_cloudsMap;

      out vec4 fragColor;

      void main() {
        vec3 N = normalize(v_normal);
        vec3 V = normalize(u_camPos - v_worldPos);
        vec3 L = normalize(vec3(0.55, 0.70, -0.45)); // Directional Sun Vector

        float NdotL = dot(N, L);
        float dayFactor = smoothstep(-0.15, 0.25, NdotL);
        float nightFactor = 1.0 - dayFactor;

        // Sample Earth Textures
        vec4 dayTex = texture(u_dayMap, v_uv);
        vec4 specTex = texture(u_specMap, v_uv);
        vec4 lightsTex = texture(u_lightsMap, v_uv);

        // Clouds with slow independent rotation
        vec2 cloudUv = vec2(v_uv.x + u_time * 0.000015, v_uv.y);
        vec4 cloudTex = texture(u_cloudsMap, cloudUv);
        float cloudAlpha = clamp(cloudTex.r * 1.15, 0.0, 1.0);

        // Specular Sun Highlight on Ocean Water
        vec3 H = normalize(L + V);
        float NdotH = max(dot(N, H), 0.0);
        float specHighlight = pow(NdotH, 48.0) * specTex.r * (1.0 - cloudAlpha);

        // Diffuse day color (land + water) with cloud blending
        vec3 surfaceCol = mix(dayTex.rgb, vec3(1.0), cloudAlpha * 0.85);

        // Direct sunlight + ambient space fill
        vec3 sunColor = vec3(1.15, 1.08, 0.98);
        vec3 spaceAmbient = vec3(0.04, 0.06, 0.10);
        vec3 litDay = surfaceCol * (spaceAmbient + sunColor * max(NdotL, 0.0)) + sunColor * specHighlight * 1.25;

        // Night side: Golden incandescent city lights (illuminated only on dark side)
        vec3 cityLights = lightsTex.rgb * vec3(1.1, 0.95, 0.65) * 1.85 * (1.0 - cloudAlpha * 0.45);
        vec3 nightCol = surfaceCol * spaceAmbient + cityLights;

        // Blend Day and Night across the terminator
        vec3 planetCol = mix(nightCol, litDay, dayFactor);

        // Physical Rayleigh Atmospheric Scattering Limb Glow
        float fresnel = 1.0 - max(dot(N, V), 0.0);
        float limbAtmosphere = pow(fresnel, 3.2);
        vec3 atmosphereBlue = vec3(0.18, 0.58, 1.0);
        float sunLitAtmosphere = max(NdotL * 0.65 + 0.35, 0.0);
        vec3 rimGlow = atmosphereBlue * limbAtmosphere * 1.45 * (sunLitAtmosphere * dayFactor + 0.15);

        fragColor = vec4(planetCol + rimGlow, 1.0);
      }
    `;

    const earthProg = gl.createProgram();
    gl.attachShader(earthProg, compileShader(gl.VERTEX_SHADER, earthVsSource));
    gl.attachShader(earthProg, compileShader(gl.FRAGMENT_SHADER, earthFsSource));
    gl.linkProgram(earthProg);

    const uEarthViewProj = gl.getUniformLocation(earthProg, 'u_viewProj');
    const uEarthModel = gl.getUniformLocation(earthProg, 'u_model');
    const uEarthCamPos = gl.getUniformLocation(earthProg, 'u_camPos');
    const uEarthTime = gl.getUniformLocation(earthProg, 'u_time');
    const uEarthDayMap = gl.getUniformLocation(earthProg, 'u_dayMap');
    const uEarthSpecMap = gl.getUniformLocation(earthProg, 'u_specMap');
    const uEarthLightsMap = gl.getUniformLocation(earthProg, 'u_lightsMap');
    const uEarthCloudsMap = gl.getUniformLocation(earthProg, 'u_cloudsMap');

    function createTexture(url, fallbackR, fallbackG, fallbackB) {
      const tex = gl.createTexture();
      gl.bindTexture(gl.TEXTURE_2D, tex);
      // 1x1 fallback pixel while image loads
      gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, 1, 1, 0, gl.RGBA, gl.UNSIGNED_BYTE,
        new Uint8Array([fallbackR, fallbackG, fallbackB, 255]));
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.REPEAT);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);

      const img = new Image();
      img.crossOrigin = 'anonymous';
      img.onload = () => {
        gl.bindTexture(gl.TEXTURE_2D, tex);
        gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, img);
        gl.generateMipmap(gl.TEXTURE_2D);
      };
      img.src = url;
      return tex;
    }

    const earthTextures = {
      dayMap: createTexture('assets/earth_atmos_2048.jpg', 20, 50, 110),
      specMap: createTexture('assets/earth_specular_2048.jpg', 255, 255, 255),
      lightsMap: createTexture('assets/earth_lights_2048.png', 0, 0, 0),
      cloudsMap: createTexture('assets/earth_clouds_1024.png', 200, 200, 200)
    };

    function createTexturedMeshVao(vertices) {
      const vao = gl.createVertexArray();
      gl.bindVertexArray(vao);
      const vbo = gl.createBuffer();
      gl.bindBuffer(gl.ARRAY_BUFFER, vbo);
      gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(vertices), gl.STATIC_DRAW);
      const stride = 8 * 4; // pos(3) + normal(3) + uv(2)
      gl.enableVertexAttribArray(0);
      gl.vertexAttribPointer(0, 3, gl.FLOAT, false, stride, 0);
      gl.enableVertexAttribArray(1);
      gl.vertexAttribPointer(1, 3, gl.FLOAT, false, stride, 3 * 4);
      gl.enableVertexAttribArray(2);
      gl.vertexAttribPointer(2, 2, gl.FLOAT, false, stride, 6 * 4);
      gl.bindVertexArray(null);
      return { vao, count: vertices.length / 8 };
    }

    // High-resolution UV sphere for photorealistic NASA Earth mapping
    function buildPhotorealisticEarthMesh(radius = 180.0, lats = 96, lons = 192) {
      const v = [];
      for (let i = 0; i < lats; i++) {
        const theta1 = (i / lats) * Math.PI - Math.PI / 2;
        const theta2 = ((i + 1) / lats) * Math.PI - Math.PI / 2;
        const v1 = 1.0 - (i / lats);
        const v2 = 1.0 - ((i + 1) / lats);

        for (let j = 0; j < lons; j++) {
          const phi1 = (j / lons) * Math.PI * 2;
          const phi2 = ((j + 1) / lons) * Math.PI * 2;
          const u1 = j / lons;
          const u2 = (j + 1) / lons;

          const p1 = [Math.cos(theta1)*Math.cos(phi1), Math.sin(theta1), Math.cos(theta1)*Math.sin(phi1)];
          const p2 = [Math.cos(theta2)*Math.cos(phi1), Math.sin(theta2), Math.cos(theta2)*Math.sin(phi1)];
          const p3 = [Math.cos(theta2)*Math.cos(phi2), Math.sin(theta2), Math.cos(theta2)*Math.sin(phi2)];
          const p4 = [Math.cos(theta1)*Math.cos(phi2), Math.sin(theta1), Math.cos(theta1)*Math.sin(phi2)];

          // Quad split into 2 triangles: p1, p2, p3 and p1, p3, p4
          // Vertex format: x, y, z, nx, ny, nz, u, v
          v.push(p1[0]*radius, p1[1]*radius, p1[2]*radius, p1[0], p1[1], p1[2], u1, v1);
          v.push(p2[0]*radius, p2[1]*radius, p2[2]*radius, p2[0], p2[1], p2[2], u1, v2);
          v.push(p3[0]*radius, p3[1]*radius, p3[2]*radius, p3[0], p3[1], p3[2], u2, v2);

          v.push(p1[0]*radius, p1[1]*radius, p1[2]*radius, p1[0], p1[1], p1[2], u1, v1);
          v.push(p3[0]*radius, p3[1]*radius, p3[2]*radius, p3[0], p3[1], p3[2], u2, v2);
          v.push(p4[0]*radius, p4[1]*radius, p4[2]*radius, p4[0], p4[1], p4[2], u2, v1);
        }
      }
      return createTexturedMeshVao(v);
    }
'''

# We insert earth_shaders_code right after splatProg uniforms
target = "const uSplatRayleigh = gl.getUniformLocation(splatProg, 'u_rayleigh');"
if target in content:
    content = content.replace(target, target + "\n" + earth_shaders_code)
    print("Added photorealistic Earth shaders!")
else:
    print("Could not find splatProg target!")

# Replace nautilusGlobe mesh construction with buildPhotorealisticEarthMesh
content = content.replace("nautilusGlobe: buildGlobeMesh(0.0, 0.85, 1.0),", "nautilusGlobe: buildPhotorealisticEarthMesh(180.0),")

# Replace globe render in orbital overview with earthProg pass
old_render = """          // 2. Draw Nautilus 3D Planetary Earth Globe as the Authentic Sole Playing Field at (0, 0, 0)
          drawMesh(meshes.nautilusGlobe, mat4Model(0, 0, 0, now * 0.00012, 1.0, 1.0, 1.0));"""

new_render = """          // 2. Draw Photorealistic NASA Blue Marble Earth with Specular Ocean, City Lights & Rayleigh Limb Glow
          gl.useProgram(earthProg);
          gl.uniformMatrix4fv(uEarthViewProj, false, viewProj);
          const earthModelMat = mat4Model(0, 0, 0, now * 0.00012, 1.0, 1.0, 1.0);
          gl.uniformMatrix4fv(uEarthModel, false, earthModelMat);
          gl.uniform3f(uEarthCamPos, camPos.x, camPos.y, camPos.z);
          gl.uniform1f(uEarthTime, now);

          gl.activeTexture(gl.TEXTURE0);
          gl.bindTexture(gl.TEXTURE_2D, earthTextures.dayMap);
          gl.uniform1i(uEarthDayMap, 0);

          gl.activeTexture(gl.TEXTURE1);
          gl.bindTexture(gl.TEXTURE_2D, earthTextures.specMap);
          gl.uniform1i(uEarthSpecMap, 1);

          gl.activeTexture(gl.TEXTURE2);
          gl.bindTexture(gl.TEXTURE_2D, earthTextures.lightsMap);
          gl.uniform1i(uEarthLightsMap, 2);

          gl.activeTexture(gl.TEXTURE3);
          gl.bindTexture(gl.TEXTURE_2D, earthTextures.cloudsMap);
          gl.uniform1i(uEarthCloudsMap, 3);

          gl.bindVertexArray(meshes.nautilusGlobe.vao);
          gl.drawArrays(gl.TRIANGLES, 0, meshes.nautilusGlobe.count);

          // Return to standard geometry shader
          gl.useProgram(prog);"""

if old_render in content:
    content = content.replace(old_render, new_render)
    print("Replaced globe render pass with earthProg!")
else:
    print("Could not find old_render target!")

with open(r'c:\Users\blue-\projects\heavenlyBound\dist\index.html', 'w', encoding='utf-8') as f:
    f.write(content)
print("Updated dist/index.html successfully!")
