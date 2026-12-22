// Cartesian indexed-framebuffer presenter: WebGL2 palette lookup with optional
// pixel-grid / CRT shader (matching pixel-ssh and retro-pixel-factory), plus a
// 2D-canvas fallback when WebGL2 is unavailable.

export const FX_PRESETS = {
  crisp: { scanlines: 0.0, pixelGrid: 0.0, mask: 0.0, curvature: 0.0 },
  grid: { scanlines: 0.0, pixelGrid: 0.45, mask: 0.0, curvature: 0.0 },
  crt: { scanlines: 0.55, pixelGrid: 0.4, mask: 0.28, curvature: 0.14 },
};

const VERT_SRC = `#version 300 es
layout(location = 0) in vec2 a_pos;
out vec2 v_uv;
void main() {
  v_uv = (a_pos + 1.0) * 0.5;
  v_uv.y = 1.0 - v_uv.y;
  gl_Position = vec4(a_pos, 0.0, 1.0);
}`;

const FRAG_SRC = `#version 300 es
precision highp float;
in vec2 v_uv;
uniform sampler2D u_indices;
uniform sampler2D u_palette;
uniform vec2 u_resolution;
uniform float u_scanlines;
uniform float u_pixel_grid;
uniform float u_mask;
uniform float u_curvature;
out vec4 outColor;

vec4 palette_color(float index) {
  return texelFetch(u_palette, ivec2(int(index * 255.0 + 0.5), 0), 0);
}

void main() {
  vec2 uv = v_uv;
  if (u_curvature > 0.001) {
    vec2 cc = uv * 2.0 - 1.0;
    vec2 off = cc.yx / 3.0;
    uv = cc + cc * off * off * (u_curvature * 0.28);
    uv = (uv + 1.0) * 0.5;
    if (uv.x < 0.0 || uv.x > 1.0 || uv.y < 0.0 || uv.y > 1.0) {
      outColor = vec4(0.02, 0.02, 0.03, 1.0);
      return;
    }
  }
  float idx = texture(u_indices, uv).r;
  vec3 color = palette_color(idx).rgb;
  if (u_scanlines > 0.001) {
    float pos_y = fract(uv.y * u_resolution.y);
    float d = abs(pos_y - 0.5) * 2.0;
    float beam = exp(-d * d * 3.5);
    float lum = dot(color, vec3(0.299, 0.587, 0.114));
    color *= mix(1.0, mix(beam * 1.08, 1.0, lum * 0.35), u_scanlines);
  }
  if (u_pixel_grid > 0.001) {
    vec2 g = fract(uv * u_resolution);
    vec2 e = min(g, 1.0 - g);
    float border = smoothstep(0.0, 0.14, min(e.x, e.y));
    color *= mix(1.0, border, u_pixel_grid * 0.65);
  }
  if (u_mask > 0.001) {
    float phase = gl_FragCoord.x * 2.0943951;
    vec3 mask = vec3(
      0.5 + 0.5 * sin(phase),
      0.5 + 0.5 * sin(phase + 2.0943951),
      0.5 + 0.5 * sin(phase + 4.1887902)
    );
    color *= mix(vec3(1.0), mask * 1.35, u_mask);
  }
  outColor = vec4(color, 1.0);
}`;

function compile(gl, type, src) {
  const sh = gl.createShader(type);
  gl.shaderSource(sh, src);
  gl.compileShader(sh);
  if (!gl.getShaderParameter(sh, gl.COMPILE_STATUS)) {
    const log = gl.getShaderInfoLog(sh);
    gl.deleteShader(sh);
    throw new Error(`shader compile failed: ${log}`);
  }
  return sh;
}

function makeTexture(gl, unit) {
  const tex = gl.createTexture();
  gl.activeTexture(gl.TEXTURE0 + unit);
  gl.bindTexture(gl.TEXTURE_2D, tex);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.NEAREST);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
  return tex;
}

function createWebGlPresenter(canvas, gl) {
  const prog = gl.createProgram();
  const vs = compile(gl, gl.VERTEX_SHADER, VERT_SRC);
  const fs = compile(gl, gl.FRAGMENT_SHADER, FRAG_SRC);
  gl.attachShader(prog, vs);
  gl.attachShader(prog, fs);
  gl.linkProgram(prog);
  if (!gl.getProgramParameter(prog, gl.LINK_STATUS)) {
    throw new Error(`program link failed: ${gl.getProgramInfoLog(prog)}`);
  }
  gl.useProgram(prog);

  const buf = gl.createBuffer();
  gl.bindBuffer(gl.ARRAY_BUFFER, buf);
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 1, -1, -1, 1, 1, 1]), gl.STATIC_DRAW);
  gl.enableVertexAttribArray(0);
  gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);

  gl.pixelStorei(gl.UNPACK_ALIGNMENT, 1);
  const idxTex = makeTexture(gl, 0);
  const palTex = makeTexture(gl, 1);
  gl.uniform1i(gl.getUniformLocation(prog, 'u_indices'), 0);
  gl.uniform1i(gl.getUniformLocation(prog, 'u_palette'), 1);

  const uRes = gl.getUniformLocation(prog, 'u_resolution');
  const uScan = gl.getUniformLocation(prog, 'u_scanlines');
  const uGrid = gl.getUniformLocation(prog, 'u_pixel_grid');
  const uMask = gl.getUniformLocation(prog, 'u_mask');
  const uCurv = gl.getUniformLocation(prog, 'u_curvature');

  let texW = 0, texH = 0;
  let fx = FX_PRESETS.crisp;
  let scale = 1;

  const ensureSize = (w, h) => {
    const drawW = w * scale;
    const drawH = h * scale;
    if (canvas.width !== drawW || canvas.height !== drawH) {
      canvas.width = drawW;
      canvas.height = drawH;
    }
    gl.viewport(0, 0, drawW, drawH);
    if (texW !== w || texH !== h) {
      texW = w;
      texH = h;
      gl.activeTexture(gl.TEXTURE0);
      gl.bindTexture(gl.TEXTURE_2D, idxTex);
      gl.texImage2D(gl.TEXTURE_2D, 0, gl.R8, w, h, 0, gl.RED, gl.UNSIGNED_BYTE, null);
    }
  };

  const uploadPalette = (rgb768) => {
    const rgba = new Uint8Array(256 * 4);
    for (let i = 0; i < 256; i++) {
      rgba[i * 4] = rgb768[i * 3];
      rgba[i * 4 + 1] = rgb768[i * 3 + 1];
      rgba[i * 4 + 2] = rgb768[i * 3 + 2];
      rgba[i * 4 + 3] = 255;
    }
    gl.activeTexture(gl.TEXTURE1);
    gl.bindTexture(gl.TEXTURE_2D, palTex);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, 256, 1, 0, gl.RGBA, gl.UNSIGNED_BYTE, rgba);
  };

  return {
    backend: 'webgl2',
    setFx(name) {
      fx = FX_PRESETS[name] || FX_PRESETS.crisp;
    },
    // Device pixels to one of the engine's, a whole number.
    setScale(n) { scale = n; },
    present(page, hud) {
      const w = page.width(), h = page.height();
      ensureSize(w, h);
      page.render(hud);
      // Every frame: a hallucinating hero's palette turns with the clock.
      uploadPalette(page.palette());
      gl.useProgram(prog);
      gl.activeTexture(gl.TEXTURE0);
      gl.bindTexture(gl.TEXTURE_2D, idxTex);
      gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, 0, w, h, gl.RED, gl.UNSIGNED_BYTE, page.indexed());
      gl.uniform2f(uRes, w, h);
      gl.uniform1f(uScan, fx.scanlines);
      gl.uniform1f(uGrid, fx.pixelGrid);
      gl.uniform1f(uMask, fx.mask);
      gl.uniform1f(uCurv, fx.curvature);
      gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
    },
    pixels() {
      const d = new Uint8Array(canvas.width * canvas.height * 4);
      gl.readPixels(0, 0, canvas.width, canvas.height, gl.RGBA, gl.UNSIGNED_BYTE, d);
      return d;
    },
  };
}

function createCanvas2dPresenter(canvas) {
  const ctx = canvas.getContext('2d');
  return {
    backend: '2d',
    canvas,
    setFx() {},
    setScale() {},
    present(page, hud) {
      const w = page.width(), h = page.height();
      if (canvas.width !== w || canvas.height !== h) {
        canvas.width = w;
        canvas.height = h;
      }
      page.render(hud);
      const img = new ImageData(new Uint8ClampedArray(page.rgba()), w, h);
      ctx.putImageData(img, 0, 0);
    },
    pixels() {
      return ctx.getImageData(0, 0, canvas.width, canvas.height).data;
    },
  };
}

// How much of a picture is not black.
export function litShare(rgba) {
  let n = 0;
  for (let i = 0; i < rgba.length; i += 4) if (rgba[i] | rgba[i + 1] | rgba[i + 2]) n++;
  return n / (rgba.length / 4);
}

export function createPresenter(canvas) {
  const gl = canvas.getContext('webgl2', { antialias: false, preserveDrawingBuffer: true });
  if (!gl) return createCanvas2dPresenter(canvas);
  let inner;
  try {
    inner = createWebGlPresenter(canvas, gl);
  } catch (err) {
    console.warn('webgl2 presenter unavailable, falling back to 2d:', err);
    // A canvas keeps its first kind of context for good: 2D needs a new one.
    const fresh = canvas.cloneNode(false);
    canvas.replaceWith(fresh);
    return createCanvas2dPresenter(fresh);
  }
  // The browser may take the GPU away (sleep, a driver reset) and give it back
  // empty: nothing is drawn between, and all of it is made again after.
  let fx = 'crisp', scale = 1;
  canvas.addEventListener('webglcontextlost', (e) => { e.preventDefault(); inner = null; });
  canvas.addEventListener('webglcontextrestored', () => {
    inner = createWebGlPresenter(canvas, gl);
    inner.setFx(fx);
    inner.setScale(scale);
  });
  return {
    backend: 'webgl2',
    canvas,
    setScale(n) { scale = n; inner?.setScale(n); },
    setFx(name) { fx = name; inner?.setFx(name); },
    present(page, hud) { inner?.present(page, hud); },
    pixels() { return inner ? inner.pixels() : new Uint8Array(4); },
  };
}
