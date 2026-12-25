/** The little that every scene needs from WebGL 2, and a glow for the lights. */
export type GL = WebGL2RenderingContext;

export function openGL(canvas: HTMLCanvasElement): GL {
  const gl = canvas.getContext('webgl2', {
    antialias: false,
    alpha: false,
    powerPreference: 'high-performance',
  });
  if (!gl) throw new Error('This scene needs WebGL 2, and this browser does not offer it.');
  gl.getExtension('EXT_color_buffer_float');
  gl.getExtension('EXT_color_buffer_half_float');
  gl.pixelStorei(gl.UNPACK_ALIGNMENT, 1);
  return gl;
}

type Value = number | readonly number[];

export class Program {
  readonly id: WebGLProgram;
  private places = new Map<string, WebGLUniformLocation | null>();
  constructor(
    private gl: GL,
    vertex: string,
    fragment: string,
  ) {
    this.id = gl.createProgram();
    for (const [type, source] of [
      [gl.VERTEX_SHADER, vertex],
      [gl.FRAGMENT_SHADER, fragment],
    ] as const) {
      const shader = gl.createShader(type);
      if (!shader) throw new Error('The graphics card is gone');
      gl.shaderSource(
        shader,
        `#version 300 es\nprecision highp float;precision highp int;precision highp sampler2D;\n${source}`,
      );
      gl.compileShader(shader);
      if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS))
        throw new Error(gl.getShaderInfoLog(shader) ?? 'A shader does not compile');
      gl.attachShader(this.id, shader);
    }
    gl.linkProgram(this.id);
    if (!gl.getProgramParameter(this.id, gl.LINK_STATUS))
      throw new Error(gl.getProgramInfoLog(this.id) ?? 'A shader does not link');
  }
  use(values: Record<string, Value> = {}, textures: Record<string, WebGLTexture> = {}) {
    const { gl } = this;
    gl.useProgram(this.id);
    let unit = 0;
    for (const [name, texture] of Object.entries(textures)) {
      gl.activeTexture(gl.TEXTURE0 + unit);
      gl.bindTexture(gl.TEXTURE_2D, texture);
      gl.uniform1i(this.at(name), unit++);
    }
    for (const [name, value] of Object.entries(values)) {
      const at = this.at(name);
      if (typeof value === 'number') gl.uniform1f(at, value);
      else if (value.length === 2) gl.uniform2fv(at, value as number[]);
      else if (value.length === 3) gl.uniform3fv(at, value as number[]);
      else if (value.length === 4) gl.uniform4fv(at, value as number[]);
      else gl.uniformMatrix4fv(at, false, value as number[]);
    }
  }
  private at(name: string) {
    if (!this.places.has(name)) this.places.set(name, this.gl.getUniformLocation(this.id, name));
    return this.places.get(name) ?? null;
  }
}

export const SCREEN = `out vec2 uv;
void main(){ vec2 p = vec2((gl_VertexID<<1)&2, gl_VertexID&2); uv = p; gl_Position = vec4(p*2.-1.,0.,1.); }`;

export function makeTexture(
  gl: GL,
  w: number,
  h: number,
  inner: number,
  type: number,
  filter: number,
) {
  const texture = gl.createTexture();
  gl.bindTexture(gl.TEXTURE_2D, texture);
  gl.texImage2D(gl.TEXTURE_2D, 0, inner, w, h, 0, gl.RGBA, type, null);
  for (const [key, value] of [
    [gl.TEXTURE_MIN_FILTER, filter],
    [gl.TEXTURE_MAG_FILTER, filter],
    [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE],
    [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE],
  ] as const)
    gl.texParameteri(gl.TEXTURE_2D, key, value);
  return texture;
}

export interface Target {
  texture: WebGLTexture;
  frame: WebGLFramebuffer;
  depth: WebGLRenderbuffer | null;
  w: number;
  h: number;
}

export function makeTarget(gl: GL, w: number, h: number, depth = false): Target {
  const texture = makeTexture(gl, w, h, gl.RGBA16F, gl.HALF_FLOAT, gl.LINEAR);
  const frame = gl.createFramebuffer();
  gl.bindFramebuffer(gl.FRAMEBUFFER, frame);
  gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, texture, 0);
  let buffer: WebGLRenderbuffer | null = null;
  if (depth) {
    buffer = gl.createRenderbuffer();
    gl.bindRenderbuffer(gl.RENDERBUFFER, buffer);
    gl.renderbufferStorage(gl.RENDERBUFFER, gl.DEPTH_COMPONENT24, w, h);
    gl.framebufferRenderbuffer(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.RENDERBUFFER, buffer);
  }
  gl.bindFramebuffer(gl.FRAMEBUFFER, null);
  return { texture, frame, depth: buffer, w, h };
}

export function dropTarget(gl: GL, target: Target) {
  gl.deleteTexture(target.texture);
  gl.deleteFramebuffer(target.frame);
  if (target.depth) gl.deleteRenderbuffer(target.depth);
}

/** Draw into `begin()`, and `end()` puts it on the screen with light that spills. */
export class Glow {
  private chain: Target[] = [];
  private down: Program;
  private up: Program;
  private last: Program;
  constructor(
    private gl: GL,
    private depth = false,
  ) {
    const frag = (body: string) =>
      `in vec2 uv; out vec4 o; uniform sampler2D t; uniform vec2 px; ${body}`;
    this.down = new Program(
      gl,
      SCREEN,
      frag(`uniform float cut; void main(){ vec3 c = vec3(0.);
        for(int i=-1;i<=1;i++) for(int j=-1;j<=1;j++){ float k = float((2-abs(i))*(2-abs(j)))/16.;
          vec3 s = min(texture(t, uv+vec2(i,j)*px).rgb, vec3(24.)); c += k*s; }
        float l = max(c.r,max(c.g,c.b)); o = vec4(c*max(l-cut,0.)/max(l,1e-4),1.); }`),
    );
    this.up = new Program(
      gl,
      SCREEN,
      frag(`void main(){ vec3 c = vec3(0.);
        for(int i=-1;i<=1;i++) for(int j=-1;j<=1;j++) c += texture(t, uv+vec2(i,j)*px).rgb*float((2-abs(i))*(2-abs(j)))/16.;
        o = vec4(c,1.); }`),
    );
    this.last = new Program(
      gl,
      SCREEN,
      `in vec2 uv; out vec4 o; uniform sampler2D t, b; uniform float bloom, light, seed;
      vec3 film(vec3 x){ return clamp((x*(2.51*x+.03))/(x*(2.43*x+.59)+.14),0.,1.); }
      void main(){ vec3 c = texture(t,uv).rgb + texture(b,uv).rgb*bloom; vec2 q = uv-.5;
        c *= light*(1.-dot(q,q)*.55); c = pow(film(c), vec3(1./2.2));
        float n = fract(sin(dot(gl_FragCoord.xy+seed,vec2(12.9898,78.233)))*43758.5453);
        o = vec4(c+(n-.5)/90.,1.); }`,
    );
  }
  resize(w: number, h: number) {
    for (const target of this.chain) dropTarget(this.gl, target);
    this.chain = [makeTarget(this.gl, w, h, this.depth)];
    for (let k = 1; k < 7; k++)
      this.chain.push(makeTarget(this.gl, Math.max(2, w >> k), Math.max(2, h >> k)));
  }
  begin() {
    const { gl } = this;
    const [first] = this.chain;
    if (!first) throw new Error('resize first');
    gl.bindFramebuffer(gl.FRAMEBUFFER, first.frame);
    gl.viewport(0, 0, first.w, first.h);
    gl.clearColor(0, 0, 0, 1);
    gl.clear(gl.COLOR_BUFFER_BIT | (this.depth ? gl.DEPTH_BUFFER_BIT : 0));
  }
  end({ bloom = 0.5, light = 1, cut = 0.6 } = {}) {
    const { gl, chain } = this;
    const [first] = chain;
    if (!first) return;
    gl.disable(gl.DEPTH_TEST);
    gl.disable(gl.BLEND);
    for (let k = 1; k < chain.length; k++) {
      const [from, to] = [chain[k - 1] as Target, chain[k] as Target];
      gl.bindFramebuffer(gl.FRAMEBUFFER, to.frame);
      gl.viewport(0, 0, to.w, to.h);
      this.down.use({ px: [1 / from.w, 1 / from.h], cut: k === 1 ? cut : 0 }, { t: from.texture });
      gl.drawArrays(gl.TRIANGLES, 0, 3);
    }
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.ONE, gl.ONE);
    for (let k = chain.length - 1; k > 1; k--) {
      const [from, to] = [chain[k] as Target, chain[k - 1] as Target];
      gl.bindFramebuffer(gl.FRAMEBUFFER, to.frame);
      gl.viewport(0, 0, to.w, to.h);
      this.up.use({ px: [1 / from.w, 1 / from.h] }, { t: from.texture });
      gl.drawArrays(gl.TRIANGLES, 0, 3);
    }
    gl.disable(gl.BLEND);
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.viewport(0, 0, gl.drawingBufferWidth, gl.drawingBufferHeight);
    this.last.use(
      { bloom: bloom / 3, light, seed: Math.random() * 100 },
      { t: first.texture, b: (chain[1] as Target).texture },
    );
    gl.drawArrays(gl.TRIANGLES, 0, 3);
  }
}

/** Column-major 4x4 matrices. */
export const perspective = (fov: number, aspect: number, near: number, far: number) => {
  const f = 1 / Math.tan(fov / 2);
  return [
    f / aspect,
    0,
    0,
    0,
    0,
    f,
    0,
    0,
    0,
    0,
    (far + near) / (near - far),
    -1,
    0,
    0,
    (2 * far * near) / (near - far),
    0,
  ];
};

/** Numbers that go to the vertices, or one group for each copy when `each` is 1. */
export function feed(
  gl: GL,
  place: number,
  size: number,
  { each = 0, stride = 0, from = 0, type = gl.FLOAT as number, scaled = false } = {},
) {
  gl.enableVertexAttribArray(place);
  gl.vertexAttribPointer(place, size, type, scaled, stride, from);
  gl.vertexAttribDivisor(place, each);
}

export function makeBuffer(gl: GL, data: AllowSharedBufferSource | number, usage: number) {
  const buffer = gl.createBuffer();
  gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
  if (typeof data === 'number') gl.bufferData(gl.ARRAY_BUFFER, data, usage);
  else gl.bufferData(gl.ARRAY_BUFFER, data, usage);
  return buffer;
}

/** A box from 0 to 1 in y, centered in x and z: position and normal, 36 corners. */
export function boxCorners() {
  const out: number[] = [];
  for (let axis = 0; axis < 3; axis++)
    for (const side of [-1, 1]) {
      const [u, v] = [(axis + 1) % 3, (axis + 2) % 3];
      const order = side > 0 ? [0, 1, 2, 2, 1, 3] : [0, 2, 1, 1, 2, 3];
      for (const k of order) {
        const p = [0, 0, 0];
        p[axis] = side / 2;
        p[u] = (k & 1) - 0.5;
        p[v] = (k >> 1) - 0.5;
        const n = [0, 0, 0];
        n[axis] = side;
        out.push(p[0] as number, (p[1] as number) + 0.5, p[2] as number, ...n);
      }
    }
  return new Float32Array(out);
}

export const lose = (gl: GL) => gl.getExtension('WEBGL_lose_context')?.loseContext();

/** Without a graphics card the processor paints everything, and the scenes have to be smaller. */
export function paintsAlone() {
  const gl = document.createElement('canvas').getContext('webgl2');
  if (!gl) return false;
  const info = gl.getExtension('WEBGL_debug_renderer_info');
  const name = String(gl.getParameter(info?.UNMASKED_RENDERER_WEBGL ?? gl.RENDERER));
  lose(gl);
  return /swiftshader|llvmpipe|software|basic render/i.test(name);
}
