import { floor, look, type V3 } from '@kit/theatre/camera.ts';
import { boxCorners, feed, Glow, lose, makeBuffer, openGL, Program } from '@kit/theatre/gl.ts';
import { Clock, type Create, load, many } from '@kit/theatre/scene.ts';

const FOG = `uniform vec3 eye; uniform float dawn, half_;
vec3 fog(vec3 c, vec3 at){ float d = length(at-eye); vec3 night = mix(vec3(.006,.008,.016),vec3(.075,.022,.006),dawn);
  return mix(c, night, 1.-exp(-d*d/(half_*half_*5.))); }`;

export const create: Create = async (canvas, { small, sound }) => {
  const gl = openGL(canvas);
  const engine = await load('fever');
  const n = small ? 120 : 186;
  const half = n / 2;
  const carCount = small ? 1500 : 5200;
  let seed = 11;
  engine.init(n, seed, carCount);
  const glow = new Glow(gl, true);

  const boxes = new Program(
    gl,
    `layout(location=0) in vec3 p; layout(location=1) in vec3 m; layout(location=2) in vec4 a; layout(location=3) in vec4 b;
    uniform mat4 view; out vec3 at, side, own; out vec4 info; out vec2 size;
    void main(){ own = p; side = m; info = b; size = a.zw; vec3 s = vec3(a.z,b.x,a.w);
      at = p*s+vec3(a.x,0.,a.y); gl_Position = view*vec4(at,1.); }`,
    `in vec3 at, side, own; in vec4 info; in vec2 size; out vec4 o; uniform float time; ${FOG}
    float hash(vec3 p){ p = fract(p*vec3(.1031,.1030,.0973)); p += dot(p,p.yxz+33.33); return fract((p.x+p.y)*p.z); }
    void main(){ float h = info.x, heat = info.y, done = info.z, seed = info.w;
      vec3 l = normalize(vec3(.4,.8,-.3)); float day = .35+.65*max(dot(side,l),0.);
      vec3 wall = mix(vec3(.0065,.0075,.012),vec3(.016,.009,.006),done)*day*1.6;
      vec3 c = wall;
      if(side.y < .5){
        float u = (abs(side.x)>.5 ? at.z : at.x)*4.5, v = at.y*4.2; vec2 g = vec2(u,v);
        vec2 f = fract(g), w = fwidth(g); float soft = clamp(1.4-max(w.x,w.y)*1.6,0.,1.);
        float pane = step(.24,f.x)*step(f.x,.78)*step(.28,f.y)*step(f.y,.76);
        float r = hash(vec3(floor(g),floor(seed*997.)+side.x*3.+side.z*7.));
        float on = step(mix(.80,.42,done), r + .04*sin(time*.6+r*90.));
        vec3 cold = mix(vec3(.60,.52,.36),vec3(.28,.52,.60),step(.93,r))*.55, warm = mix(vec3(1.,.46,.12),vec3(1.,.72,.38),r)*1.05;
        vec3 lit = mix(cold,warm,done)*on;
        c += mix(lit*.24, lit*pane*1.5, soft)*(h>.3?1.:.4);
        // The sharp edges of what has been rewritten.
        float e = min(.5-abs(abs(side.x)>.5?own.z:own.x), (1.-own.y)*h*.6);
        c += vec3(1.,.33,.07)*done*smoothstep(.05,.0,e)*.85;
        // The work climbs from the street.
        float line = own.y-(1.-heat*.2); c += vec3(1.,.30,.05)*heat*(1.6*exp(-own.y*3.)+.55)+vec3(1.,.55,.2)*heat*3.*smoothstep(.10,0.,abs(line));
      } else { float e = .5-max(abs(own.x),abs(own.z)); c += vec3(1.,.33,.07)*(done*smoothstep(.07,0.,e)*1.1+heat*2.2);
        c += vec3(.9,.05,.03)*step(.965,fract(seed*7.3))*step(6.,h)*smoothstep(.14,.0,length(own.xz))*(.5+.5*sin(time*2.+seed*40.))*9.; }
      o = vec4(fog(c,at),1.); }`,
  );
  const ground = new Program(
    gl,
    `const vec2 q[4] = vec2[4](vec2(-1.,-1.),vec2(1.,-1.),vec2(-1.,1.),vec2(1.,1.)); uniform mat4 view; uniform float wide; out vec3 at;
    void main(){ vec2 p = q[gl_VertexID]*wide; at = vec3(p.x,0.,p.y); gl_Position = view*vec4(at,1.); }`,
    `in vec3 at; out vec4 o; uniform sampler2D light; uniform vec2 hand; uniform float time, reach; ${FOG}
    void main(){ vec2 g = at.xz+half_; vec2 s = abs(mod(g+3.,6.)-3.); float road = 1.-smoothstep(.40,.5,min(s.x,s.y));
      float in_ = 1.-smoothstep(.96,1.02,length(at.xz)/half_);
      vec3 c = mix(vec3(.010,.011,.015),vec3(.020,.021,.027),road)*in_;
      float dash = step(.5,fract((s.x<s.y?g.y:g.x)*1.5))*smoothstep(.05,.02,min(s.x,s.y)); c += vec3(.10,.09,.07)*dash*in_*road;
      float l = texture(light,(g+.5)/(half_*2.)).r*1.6; c += vec3(1.,.27,.05)*l*(.25+.75*road)*in_*1.1;
      float d = length(at.xz-hand); c += vec3(1.,.45,.15)*(smoothstep(.22,0.,abs(d-reach-.35*sin(time*4.)))*1.1+smoothstep(reach,0.,d)*.14)*in_;
      o = vec4(fog(c,at),1.); }`,
  );
  const dots = new Program(
    gl,
    `layout(location=0) in vec4 c; uniform mat4 view; uniform float high; uniform vec3 eye; out vec3 color;
    void main(){ vec3 at = vec3(c.x,.10,c.y); gl_Position = view*vec4(at,1.); float d = gl_Position.w; vec3 way = c.w<.5?vec3(c.z,0.,0.):vec3(0.,0.,c.z);
      bool front = dot(way,eye-at)>0.; color = (front?vec3(1.,.88,.66):vec3(1.,.10,.04))*(front?1.3:.9); gl_PointSize = clamp(high*.15/d,1.,7.); }`,
    `in vec3 color; out vec4 o; void main(){ float r = length(gl_PointCoord-.5); o = vec4(color*smoothstep(.5,.1,r),1.); }`,
  );
  const embers = new Program(
    gl,
    `layout(location=0) in vec4 a; layout(location=1) in vec4 b; uniform mat4 view; uniform float high, time; out float glow;
    float hash(float n){ return fract(sin(n)*43758.5453); }
    void main(){ float k = float(gl_VertexID)+b.w*917.; float t = fract(time*(.25+.4*hash(k))+hash(k*3.1)); glow = b.y*(1.-t);
      vec3 at = vec3(a.x+(hash(k*1.7)-.5)*a.z,b.x+t*4.5,a.y+(hash(k*2.3)-.5)*a.w); at.xz += vec2(sin(t*7.+k),cos(t*6.+k))*.35*t;
      gl_Position = b.y>.02 ? view*vec4(at,1.) : vec4(2.,2.,2.,1.); gl_PointSize = clamp(high*.13/max(gl_Position.w,.1),1.,6.); }`,
    `in float glow; out vec4 o; void main(){ float r = length(gl_PointCoord-.5); o = vec4(vec3(1.,.42,.10)*glow*4.*smoothstep(.5,0.,r),1.); }`,
  );

  const most = n * n;
  const corners = makeBuffer(gl, boxCorners(), gl.STATIC_DRAW);
  const lots = makeBuffer(gl, most * 32, gl.DYNAMIC_DRAW);
  const cars = makeBuffer(gl, carCount * 16, gl.DYNAMIC_DRAW);
  const [forBoxes, forCars, forEmbers] = [0, 1, 2].map(() => gl.createVertexArray());
  gl.bindVertexArray(forBoxes as WebGLVertexArrayObject);
  gl.bindBuffer(gl.ARRAY_BUFFER, corners);
  feed(gl, 0, 3, { stride: 24 });
  feed(gl, 1, 3, { stride: 24, from: 12 });
  gl.bindBuffer(gl.ARRAY_BUFFER, lots);
  feed(gl, 2, 4, { stride: 32, each: 1 });
  feed(gl, 3, 4, { stride: 32, from: 16, each: 1 });
  gl.bindVertexArray(forEmbers as WebGLVertexArrayObject);
  feed(gl, 0, 4, { stride: 32, each: 1 });
  feed(gl, 1, 4, { stride: 32, from: 16, each: 1 });
  gl.bindVertexArray(forCars as WebGLVertexArrayObject);
  gl.bindBuffer(gl.ARRAY_BUFFER, cars);
  feed(gl, 0, 4);

  const light = gl.createTexture();
  gl.bindTexture(gl.TEXTURE_2D, light);
  gl.texImage2D(gl.TEXTURE_2D, 0, gl.R8, n, n, 0, gl.RED, gl.UNSIGNED_BYTE, null);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
  const bytes = new Uint8Array(n * n);

  let speed = 2.4;
  let angle = 0.4;
  let aspect = 1;
  let high = 1;
  let rest = 0;
  let quiet = 0;
  const clock = new Clock();
  const again = () => {
    seed += 7;
    engine.init(n, seed, carCount);
    rest = 0;
    quiet = 0;
  };

  return {
    controls: [
      {
        kind: 'dial',
        id: 'speed',
        label: 'How contagious',
        value: speed,
        min: 0.6,
        max: 8,
        step: 0.2,
      },
      { kind: 'action', id: 'new', label: 'Another city, without Rust' },
    ],
    resize(w, h) {
      aspect = w / h;
      high = h;
      glow.resize(w, h);
    },
    set(id, value) {
      if (id === 'speed') speed = Number(value);
      if (id === 'new') again();
    },
    frame(time, dt, pointer) {
      angle += dt * (pointer.down ? 0.01 : 0.045);
      const count = engine.count();
      const share = engine.done() / count;
      const far = half * (0.66 + 0.12 * Math.sin(time * 0.07)) * Math.max(1, 1.5 / aspect);
      const eye: V3 = [
        Math.cos(angle) * far,
        half * (0.27 + 0.07 * Math.sin(time * 0.05)) * Math.max(1, 1.25 / aspect),
        Math.sin(angle) * far,
      ];
      const camera = look(eye, [0, half * 0.045, 0], 0.72, aspect, 0.5, half * 8);
      const where = pointer.idle ? null : floor(camera, pointer.x, pointer.y);
      const working = engine.working();
      if (where && pointer.down) {
        engine.ignite(where[0], where[2], 2.6);
        sound.hit('spark', { volume: 0.5, every: 0.25 });
      }
      quiet = working === 0 ? quiet + dt : 0;
      if (share < 0.02 && quiet > 1.4 && pointer.idle) {
        const a = Math.random() * 6.28;
        const r = Math.random() * half * 0.35;
        engine.ignite(Math.cos(a) * r, Math.sin(a) * r, 2.2);
      }
      if (share > 0.9 && working < count * 0.002) rest += dt;
      if (rest > 9) again();
      clock.run(() => engine.step(dt, speed));

      const lit = new Float32Array(engine.memory.buffer, engine.light(), n * n);
      for (let k = 0; k < bytes.length; k++) bytes[k] = Math.min(255, (lit[k] as number) * 159);
      gl.bindTexture(gl.TEXTURE_2D, light);
      gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, 0, n, n, gl.RED, gl.UNSIGNED_BYTE, bytes);
      gl.bindBuffer(gl.ARRAY_BUFFER, lots);
      gl.bufferSubData(
        gl.ARRAY_BUFFER,
        0,
        new Float32Array(engine.memory.buffer, engine.lots(), count * 8),
      );
      gl.bindBuffer(gl.ARRAY_BUFFER, cars);
      gl.bufferSubData(
        gl.ARRAY_BUFFER,
        0,
        new Float32Array(engine.memory.buffer, engine.cars(), carCount * 4),
      );

      const { view } = camera;
      const air = { eye, dawn: share, half_: half, view, time };
      glow.begin();
      gl.clearColor(0.006 + 0.069 * share, 0.008 + 0.014 * share, 0.016 - 0.01 * share, 1);
      gl.clear(gl.COLOR_BUFFER_BIT);
      gl.enable(gl.DEPTH_TEST);
      gl.bindVertexArray(null);
      ground.use(
        { ...air, wide: half * 6, hand: where ? [where[0], where[2]] : [-999, 0], reach: 2.6 },
        { light },
      );
      gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
      gl.bindVertexArray(forBoxes as WebGLVertexArrayObject);
      boxes.use(air);
      gl.drawArraysInstanced(gl.TRIANGLES, 0, 36, count);
      gl.enable(gl.BLEND);
      gl.blendFunc(gl.ONE, gl.ONE);
      gl.depthMask(false);
      gl.bindVertexArray(forCars as WebGLVertexArrayObject);
      dots.use({ view, high, eye });
      gl.drawArrays(gl.POINTS, 0, carCount);
      if (working) {
        gl.bindVertexArray(forEmbers as WebGLVertexArrayObject);
        embers.use({ view, high, time });
        gl.drawArraysInstanced(gl.POINTS, 0, 5, count);
      }
      gl.depthMask(true);
      gl.disable(gl.BLEND);
      glow.end({ bloom: 0.75, cut: 0.7, light: 1.15 });
    },
    facts: () => [
      { label: `of ${many(engine.count())} programs, in Rust`, value: many(engine.done()) },
      { label: 'being rewritten now', value: many(engine.working()) },
      { label: 'per step', value: String(clock) },
    ],
    dispose: () => lose(gl),
  };
};
