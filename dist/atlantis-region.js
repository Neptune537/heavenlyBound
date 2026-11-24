(function (root) {
  'use strict';

  function sampleGrid(grid, lon, lat) {
    const [west, south, east, north] = grid.bounds;
    const u = Math.max(0, Math.min(grid.width - 1, (lon - west) / (east - west) * grid.width - 0.5));
    const v = Math.max(0, Math.min(grid.height - 1, (north - lat) / (north - south) * grid.height - 0.5));
    const x = Math.min(grid.width - 2, Math.floor(u)), y = Math.min(grid.height - 2, Math.floor(v));
    const dx = u - x, dy = v - y, i = y * grid.width + x;
    return (grid.heights[i] * (1 - dx) + grid.heights[i + 1] * dx) * (1 - dy) +
      (grid.heights[i + grid.width] * (1 - dx) + grid.heights[i + grid.width + 1] * dx) * dy;
  }

  function edgeWeight(bounds, lon, lat, fraction) {
    const [west, south, east, north] = bounds;
    const edge = Math.min((lon - west) / (east - west), (east - lon) / (east - west),
      (lat - south) / (north - south), (north - lat) / (north - south));
    const t = Math.max(0, Math.min(1, edge / fraction));
    return t * t * (3 - 2 * t);
  }

  function metersPerDegree(lat) {
    const radians = Math.PI / 180, angle = lat * radians;
    const f = 1 / 298.257223563, e2 = f * (2 - f);
    const q = 1 - e2 * Math.sin(angle) ** 2;
    return {
      east: 6378137 * Math.cos(angle) * radians / Math.sqrt(q),
      north: 6378137 * (1 - e2) * radians / q ** 1.5,
    };
  }

  function meshAxes(detail) {
    const breaks = [-32000, -8000, -2000, -700, 700, 2000, 8000, 32000];
    const counts = [12, 20, 26, 100, 26, 20, 12];
    const points = [];
    for (let i = 0; i < counts.length; i++) {
      const count = Math.max(2, Math.round(counts[i] * detail));
      for (let j = 0; j < count; j++) points.push(breaks[i] + (breaks[i + 1] - breaks[i]) * j / count);
    }
    points.push(32000);
    return points;
  }

  function* meshSteps(detail, anchor, frame, surface, grids, globePosition) {
    const axis = meshAxes(detail), perDegree = metersPerDegree(anchor.lat);
    const points = [];
    for (const z of axis) {
      for (const x of axis) {
        const lon = anchor.lon + x / perDegree.east, lat = anchor.lat - z / perDegree.north;
        let height = sampleGrid(grids[2], lon, lat);
        for (const grid of [grids[1], grids[0]]) {
          const weight = edgeWeight(grid.bounds, lon, lat, 0.12);
          height += (sampleGrid(grid, lon, lat) - height) * weight;
        }
        const range = Math.max(Math.abs(x), Math.abs(z));
        const curved = Math.max(0, Math.min(1, (range - 700) / 1300));
        const localHeight = surface(x, z);
        if (range <= 700) height = localHeight;
        else if (range < 1000) height += (localHeight - height) * (1000 - range) / 300;
        const p = globePosition(lon, lat);
        const a = lat * Math.PI / 180, b = lon * Math.PI / 180;
        const scale = 180 / 6378137 * (height - frame.elevation);
        const world = { x: p[0] + Math.cos(a) * Math.cos(b) * scale,
          y: p[1] + Math.sin(a) * scale, z: p[2] - Math.cos(a) * Math.sin(b) * scale };
        const projected = frame.fromGlobe(world);
        points.push([x + (projected.x - x) * curved, height + (projected.y - height) * curved,
          z + (projected.z - z) * curved, lon, lat]);
      }
      yield;
    }
    const vertices = new Float32Array((axis.length - 1) ** 2 * 6 * 8);
    let offset = 0;
    function triangle(a, b, c) {
      const ux = b[0] - a[0], uy = b[1] - a[1], uz = b[2] - a[2];
      const vx = c[0] - a[0], vy = c[1] - a[1], vz = c[2] - a[2];
      const nx = uy * vz - uz * vy, ny = uz * vx - ux * vz, nz = ux * vy - uy * vx;
      const length = Math.hypot(nx, ny, nz);
      for (const p of [a, b, c]) {
        vertices.set([p[0], p[1], p[2], nx / length, ny / length, nz / length,
          (p[3] - anchor.lon), (p[4] - anchor.lat)], offset);
        offset += 8;
      }
    }
    for (let row = 0; row < axis.length - 1; row++) {
      for (let col = 0; col < axis.length - 1; col++) {
        const i = row * axis.length + col, j = i + axis.length;
        triangle(points[i], points[j], points[i + 1]);
        triangle(points[i + 1], points[j], points[j + 1]);
      }
      yield;
    }
    return vertices;
  }

  function makeMesh(...args) {
    const steps = meshSteps(...args);
    let result;
    do { result = steps.next(); } while (!result.done);
    return result.value;
  }

  async function makeMeshAsync(...args) {
    const steps = meshSteps(...args);
    const yieldFrame = () => new Promise(resolve => setTimeout(resolve, 0));
    await yieldFrame();
    let start = performance.now();
    for (;;) {
      const result = steps.next();
      if (result.done) return result.value;
      if (performance.now() - start >= 4) {
        await yieldFrame();
        start = performance.now();
      }
    }
  }

  const vertexSource = `#version 300 es
    precision highp float;
    layout(location=0) in vec3 a_position;
    layout(location=1) in vec3 a_normal;
    layout(location=2) in vec2 a_geo;
    uniform mat4 u_viewProjection;
    uniform mat4 u_model;
    out vec3 v_normal;
    out vec3 v_position;
    out vec2 v_geo;
    void main() {
      vec4 p = u_model * vec4(a_position, 1.0);
      v_position = p.xyz;
      v_normal = mat3(u_model) * a_normal;
      v_geo = a_geo;
      gl_Position = u_viewProjection * p;
    }`;

  const fragmentSource = `#version 300 es
    precision highp float;
    in vec3 v_normal;
    in vec3 v_position;
    in vec2 v_geo;
    uniform sampler2D u_wide;
    uniform sampler2D u_middle;
    uniform sampler2D u_close;
    uniform vec4 u_bounds[3];
    uniform vec3 u_eye;
    uniform vec3 u_sun;
    out vec4 color;
    vec2 uv(vec4 b) { return vec2((v_geo.x-b.x)/(b.z-b.x), (b.w-v_geo.y)/(b.w-b.y)); }
    float edge(vec2 q, float band) {
      return smoothstep(0.0, band, min(min(q.x,q.y),min(1.0-q.x,1.0-q.y)));
    }
    void main() {
      vec2 wide = uv(u_bounds[2]), middle = uv(u_bounds[1]), close = uv(u_bounds[0]);
      float alpha = edge(wide, 0.035);
      if (alpha < 0.005) discard;
      vec3 albedo = texture(u_wide, wide).rgb;
      albedo = mix(albedo, texture(u_middle, clamp(middle,0.0,1.0)).rgb, edge(middle,0.12));
      albedo = mix(albedo, texture(u_close, clamp(close,0.0,1.0)).rgb, edge(close,0.12));
      float sunlight = max(dot(normalize(v_normal), u_sun),0.0);
      vec3 lit = albedo * (vec3(0.55,0.59,0.65) + sunlight * vec3(0.47,0.44,0.37));
      float haze = smoothstep(500.0,42000.0,length(v_position-u_eye)) * 0.5;
      color = vec4(mix(lit,vec3(0.48,0.62,0.74),haze),alpha);
    }`;

  class Region {
    constructor(gl, anchor, frame, surface, globePosition) {
      Object.assign(this, { gl, anchor, frame, surface, globePosition, meshes: [], images: [] });
      this.ready = false;
    }

    async load() {
      const base = 'assets/atlantis-region/';
      const cache = root.nautilusCache || null;
      async function json(path) {
        const response = await fetch(path);
        if (!response.ok) throw new Error('Regional terrain asset unavailable: ' + path);
        return response.json();
      }
      this.manifest = cache
        ? await cache.fetchJsonNetworkFirst(base + 'manifest.json', 'v1:' + base + 'manifest.json')
        : await json(base + 'manifest.json');
      const versionTag = (this.manifest && this.manifest.prepared_utc) ? this.manifest.prepared_utc : 'v1';
      this.cacheVersion = versionTag;

      const startImageLoad = (index) => {
        const layer = this.manifest.layers[index];
        const url = base + layer.image;
        const image = new Image();
        let revoke = null;
        const decodePromise = (async () => {
          try {
            if (cache) {
              const cached = await cache.fetchImageBlobUrl(
                url,
                `region-img:${versionTag}:${layer.image}`
              );
              revoke = cached.revoke;
              image.src = cached.blobUrl;
            } else {
              image.src = url;
            }
            await image.decode();
            return { ok: true };
          } catch (error) {
            if (revoke) {
              revoke();
              revoke = null;
            }
            if (cache && image.src !== url) {
              try {
                image.src = url;
                await image.decode();
                return { ok: true };
              } catch (fallbackErr) {
                return { ok: false, error: fallbackErr };
              }
            }
            return { ok: false, error };
          }
        })();
        return {
          image,
          decodePromise,
          release: () => {
            if (revoke) {
              revoke();
              revoke = null;
            }
          },
        };
      };

      const wideLoad = startImageLoad(2);
      const grids = await Promise.all(
        this.manifest.layers.map(layer =>
          cache
            ? cache.fetchJson(base + layer.dem, `region-dem:${versionTag}:${layer.dem}`)
            : json(base + layer.dem)
        )
      );
      for (const grid of grids) {
        if (grid.width !== 257 || grid.height !== 257 || grid.heights.length !== 257 * 257 ||
            !grid.heights.every(Number.isFinite)) throw new Error('Invalid regional DEM');
      }
      const gl = this.gl;
      const compile = (type, source) => {
        const shader = gl.createShader(type);
        gl.shaderSource(shader, source);
        gl.compileShader(shader);
        if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(shader));
        return shader;
      };
      this.program = gl.createProgram();
      const vs = compile(gl.VERTEX_SHADER, vertexSource), fs = compile(gl.FRAGMENT_SHADER, fragmentSource);
      gl.attachShader(this.program, vs); gl.attachShader(this.program, fs); gl.linkProgram(this.program);
      gl.deleteShader(vs); gl.deleteShader(fs);
      if (!gl.getProgramParameter(this.program, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(this.program));
      this.uniforms = Object.fromEntries(['viewProjection', 'model', 'bounds[0]', 'wide', 'middle', 'close', 'eye', 'sun']
        .map(name => [name, gl.getUniformLocation(this.program, 'u_' + name)]));

      const buildOrLoadMesh = async (detail) => {
        const meshKey = `region-mesh:${versionTag}:lod${detail}:${this.anchor.lat.toFixed(6)},${this.anchor.lon.toFixed(6)}`;
        if (cache) {
          try {
            const cachedMesh = await cache.getCachedMesh(meshKey);
            if (cachedMesh) return cachedMesh;
          } catch (_) {}
        }
        const built = await makeMeshAsync(detail, this.anchor, this.frame, this.surface, grids, this.globePosition);
        if (cache) {
          cache.putCachedMesh(meshKey, built).catch(() => {});
        }
        return built;
      };

      this.meshes[0] = this.upload(await buildOrLoadMesh(0.25));
      await this.loadImage(base, 2, wideLoad.image, wideLoad.decodePromise, wideLoad.release);
      this.ready = true;
      this.meshes[1] = this.upload(await buildOrLoadMesh(0.5));
      await this.loadImage(base, 1);
      await new Promise(resolve => setTimeout(resolve, 0));
      this.meshes[2] = this.upload(await buildOrLoadMesh(1));
      await this.loadImage(base, 0);
    }

    upload(vertices) {
      const gl = this.gl, vao = gl.createVertexArray(), buffer = gl.createBuffer();
      gl.bindVertexArray(vao);
      gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
      gl.bufferData(gl.ARRAY_BUFFER, vertices, gl.STATIC_DRAW);
      for (const [index, size, offset] of [[0,3,0],[1,3,12],[2,2,24]]) {
        gl.enableVertexAttribArray(index);
        gl.vertexAttribPointer(index,size,gl.FLOAT,false,32,offset);
      }
      gl.bindVertexArray(null);
      return { vao, buffer, count: vertices.length / 8 };
    }

    async loadImage(base, index, preparedImage, preparedDecode, releasePrepared) {
      const cache = root.nautilusCache || null;
      const layer = this.manifest.layers[index];
      const url = base + layer.image;
      const image = preparedImage || new Image();
      let revoke = releasePrepared || null;
      try {
        if (preparedDecode) {
          const result = await preparedDecode;
          if (!result.ok) throw result.error;
        } else if (cache && !preparedImage) {
          try {
            const cached = await cache.fetchImageBlobUrl(
              url,
              `region-img:${this.cacheVersion || 'v1'}:${layer.image}`
            );
            revoke = cached.revoke;
            image.src = cached.blobUrl;
            await image.decode();
          } catch (_) {
            if (revoke) {
              revoke();
              revoke = null;
            }
            image.src = url;
            await image.decode();
          }
        } else {
          if (!preparedImage) image.src = url;
          await image.decode();
        }
        const gl = this.gl, texture = gl.createTexture();
        gl.bindTexture(gl.TEXTURE_2D,texture);
        gl.pixelStorei(gl.UNPACK_FLIP_Y_WEBGL,false);
        gl.texImage2D(gl.TEXTURE_2D,0,gl.RGB,gl.RGB,gl.UNSIGNED_BYTE,image);
        gl.generateMipmap(gl.TEXTURE_2D);
        gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MIN_FILTER,gl.LINEAR_MIPMAP_LINEAR);
        gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MAG_FILTER,gl.LINEAR);
        gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_WRAP_S,gl.CLAMP_TO_EDGE);
        gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_WRAP_T,gl.CLAMP_TO_EDGE);
        this.images[index] = { texture, bounds: layer.bounds };
      } finally {
        if (revoke) revoke();
      }
    }

    draw(viewProjection, eye, currentFrame, height) {
      if (!this.ready) return false;
      const gl = this.gl, u = this.uniforms;
      const origin = currentFrame.fromGlobe(this.frame.toGlobe({ x:0,y:0,z:0 }));
      const model = new Float32Array(16);
      for (let i = 0; i < 3; i++) {
        const point = { x:0,y:0,z:0 };
        point[['x','y','z'][i]] = 1;
        const p = currentFrame.fromGlobe(this.frame.toGlobe(point));
        model.set([p.x-origin.x,p.y-origin.y,p.z-origin.z,0],i*4);
      }
      model.set([origin.x,origin.y,origin.z,1],12);
      const localEye = this.frame.fromGlobe(currentFrame.toGlobe({ x:eye[0],y:eye[1],z:eye[2] }));
      if (Math.max(Math.abs(localEye.x),Math.abs(localEye.z)) > 65000) return false;
      gl.useProgram(this.program);
      gl.uniformMatrix4fv(u.viewProjection,false,viewProjection);
      gl.uniformMatrix4fv(u.model,false,model);
      gl.uniform3fv(u.eye,eye);
      const direction = currentFrame.fromGlobe(this.frame.toGlobe({x:0.52,y:0.78,z:-0.34}));
      const sun = [direction.x-origin.x,direction.y-origin.y,direction.z-origin.z];
      const length = Math.hypot(...sun);
      gl.uniform3fv(u.sun,sun.map(n=>n/length));
      const bounds = [];
      for (let i=0;i<3;i++) {
        const image = this.images[i] || this.images[2];
        bounds.push(image.bounds[0]-this.anchor.lon,image.bounds[1]-this.anchor.lat,
          image.bounds[2]-this.anchor.lon,image.bounds[3]-this.anchor.lat);
        gl.activeTexture(gl.TEXTURE0+i);
        gl.bindTexture(gl.TEXTURE_2D,image.texture);
      }
      gl.uniform4fv(u['bounds[0]'],bounds);
      gl.uniform1i(u.close,0); gl.uniform1i(u.middle,1); gl.uniform1i(u.wide,2);
      const lod = height > 18000 ? 0 : height > 2000 ? 1 : 2;
      const mesh = this.meshes[lod] || this.meshes[0];
      gl.enable(gl.BLEND); gl.blendFunc(gl.SRC_ALPHA,gl.ONE_MINUS_SRC_ALPHA);
      gl.bindVertexArray(mesh.vao);
      gl.drawArrays(gl.TRIANGLES,0,mesh.count);
      gl.bindVertexArray(null);
      gl.disable(gl.BLEND);
      gl.activeTexture(gl.TEXTURE0);
      return true;
    }
  }

  root.AtlantisRegion = { Region, sampleGrid, edgeWeight, metersPerDegree, meshAxes, makeMesh, makeMeshAsync };
  if (typeof module !== 'undefined') module.exports = root.AtlantisRegion;
})(globalThis);
