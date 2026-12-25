import { look, type V3 } from '@kit/theatre/camera.ts';
import { boxCorners, feed, Glow, lose, makeBuffer, openGL, Program } from '@kit/theatre/gl.ts';
import { Clock, type Control, type Create, drawWord, load, many } from '@kit/theatre/scene.ts';

const WORDS = ['FEARLESS', 'NO RACES', 'ONE OWNER', 'TRUST ME'];

export const create: Create = async (canvas, { small, sound }) => {
  const gl = openGL(canvas);
  await document.fonts.load('900 60px "Inter Variable"').catch(() => {});
  const engine = await load('hands');
  const wide = small ? 170 : 250;
  const deep = small ? 48 : 64;
  const count = small ? 7000 : 20000;
  const glow = new Glow(gl, true);
  const side = 2.4 / wide;

  const blocks = new Program(
    gl,
    `layout(location=0) in vec3 p; layout(location=1) in vec3 m; layout(location=2) in vec4 a; uniform mat4 view; uniform float side; out vec3 at, normal, own; out vec2 info;
    void main(){ float n = a.z; float h = n<.5 ? .12 : 1.1+(n-1.)*1.05; h *= side*2.2; float w = n<.5 ? .45 : .9; own = p; normal = m; info = a.zw;
      at = vec3(a.x+p.x*side*w,p.y*h,a.y+p.z*side*w); gl_Position = view*vec4(at,1.); }`,
    `in vec3 at, normal, own; in vec2 info; out vec4 o; uniform vec3 eye; uniform float over;
    void main(){ float n = info.x; vec3 l = normalize(vec3(-.5,.8,.35)); float d = .28+.85*max(dot(normal,l),0.);
      vec3 good = vec3(.93,.34,.10), twice = vec3(.62,.05,.10); vec3 c = n<.5 ? vec3(.03,.10,.12) : mix(good,twice,clamp((n-1.)*.7,0.,1.))*d*.62;
      if(n<.5) c += vec3(.10,.55,.62)*over*(normal.y>.5?1.:.3);
      vec3 v = normalize(eye-at); float s = pow(max(dot(reflect(-l,normal),v),0.),24.); c += vec3(1.,.7,.45)*s*.35*step(.5,n);
      c += vec3(1.,.62,.28)*info.y*1.5; o = vec4(c*exp(-pow(length(at.xz)*.35,4.)),1.); }`,
  );
  const floorPaint = new Program(
    gl,
    `const vec2 q[4] = vec2[4](vec2(-1.,-1.),vec2(1.,-1.),vec2(-1.,1.),vec2(1.,1.)); uniform mat4 view; out vec2 at;
    void main(){ at = q[gl_VertexID]*7.; gl_Position = view*vec4(at.x,0.,at.y,1.); }`,
    `in vec2 at; out vec4 o; uniform float time, owned; uniform vec2 rings;
    void main(){ float d = length(at*vec2(.7,1.)); vec3 c = mix(vec3(.052,.030,.022),vec3(.006,.006,.009),smoothstep(.1,2.4,d));
      vec2 g = abs(fract(at*8.)-.5); vec2 w = fwidth(at*8.); c += vec3(.030,.020,.014)*max(smoothstep(w.x*1.4,0.,.5-g.x),smoothstep(w.y*1.4,0.,.5-g.y))*exp(-d*d*.35);
      for(int k=0;k<10;k++){ float a = 6.28318*(float(k)+.5)/10.; vec2 p = vec2(cos(a)*1.75,sin(a)*1.05); float r = length(at-p);
        c += mix(vec3(.75,.12,.10),vec3(1.,.48,.14),owned)*(smoothstep(.012,0.,abs(r-.055))*.9+exp(-r*r*160.)*.5); }
      o = vec4(c,1.); }`,
  );
  const people = new Program(
    gl,
    `layout(location=0) in vec4 a; uniform mat4 view; uniform float high; out float load_;
    void main(){ gl_Position = view*vec4(a.xyz,1.); load_ = a.w; gl_PointSize = clamp(high*(.0075+.006*a.w)/gl_Position.w,1.2,9.); }`,
    `in float load_; out vec4 o; void main(){ float r = length(gl_PointCoord-.5); o = vec4(mix(vec3(.34,.36,.40),vec3(1.,.50,.16)*1.5,load_)*smoothstep(.5,.12,r),1.); }`,
  );
  const corners = makeBuffer(gl, boxCorners(), gl.STATIC_DRAW);
  const walls = makeBuffer(gl, wide * deep * 16, gl.DYNAMIC_DRAW);
  const hands = makeBuffer(gl, count * 16, gl.DYNAMIC_DRAW);
  const forBlocks = gl.createVertexArray();
  gl.bindVertexArray(forBlocks);
  gl.bindBuffer(gl.ARRAY_BUFFER, corners);
  feed(gl, 0, 3, { stride: 24 });
  feed(gl, 1, 3, { stride: 24, from: 12 });
  gl.bindBuffer(gl.ARRAY_BUFFER, walls);
  feed(gl, 2, 4, { each: 1 });
  const forHands = gl.createVertexArray();
  gl.bindVertexArray(forHands);
  gl.bindBuffer(gl.ARRAY_BUFFER, hands);
  feed(gl, 0, 4);

  let word = WORDS[0] as string;
  let turn = 0;
  let owned = false;
  let chosen = false;
  let speed = 1;
  let aspect = 1;
  let high = 1;
  let angle = 0;
  let over = 0;
  let waiting = 0;
  const clock = new Clock();
  const start = () => {
    const mask = drawWord(word || 'RUST', wide, deep);
    // The memory can grow here, so the view comes after.
    const at = engine.mask(mask.length);
    new Uint8Array(engine.memory.buffer, at, mask.length).set(mask);
    engine.init(wide, count, 7 + turn);
    over = 0;
  };
  const controls: Control[] = [
    {
      kind: 'choice',
      id: 'owned',
      label: 'The board with the number',
      value: 'free',
      options: [
        { value: 'free', label: 'Everybody touches it' },
        { value: 'owned', label: 'One owner at a time' },
      ],
    },
    { kind: 'text', id: 'word', label: 'Your word', value: word, max: 12 },
    { kind: 'dial', id: 'speed', label: 'Hurry', value: speed, min: 0.4, max: 3, step: 0.1 },
    { kind: 'action', id: 'again', label: 'Build it again' },
  ];
  const show = () => {
    const [rule, text] = controls;
    if (rule && 'value' in rule) rule.value = owned ? 'owned' : 'free';
    if (text && 'value' in text) text.value = word;
  };
  start();

  return {
    controls,
    resize(w, h) {
      aspect = w / h;
      high = h;
      glow.resize(w, h);
    },
    set(id, value) {
      if (id === 'speed') speed = Number(value);
      if (id === 'owned') {
        owned = value === 'owned';
        chosen = true;
        start();
      }
      if (id === 'again') start();
      if (id === 'word') {
        word = String(value).toUpperCase().trim();
        chosen = true;
        waiting = 0.5;
      }
    },
    frame(time, dt, pointer) {
      if (waiting > 0) {
        waiting -= dt;
        if (waiting <= 0) start();
      }
      angle = pointer.idle
        ? angle + (Math.sin(time * 0.16) * 0.42 - angle) * Math.min(1, dt)
        : angle + ((pointer.x - 0.5) * 1.3 - angle) * Math.min(1, dt * 3);
      const away = 2.0 * Math.max(1, 1.5 / aspect);
      const lift = pointer.idle ? 0.62 : 0.4 + (1 - pointer.y) * 0.6;
      const eye: V3 = [Math.sin(angle) * away, away * lift, Math.cos(angle) * away];
      const { view } = look(eye, [0, 0, 0.1], 0.72, aspect, 0.05, 30);
      const total = engine.total();
      const before = over;
      clock.run(() => engine.step(dt, speed * 0.62, owned ? 1 : 0));
      over = engine.placed() >= total ? over + dt : 0;
      if (before === 0 && over > 0) sound.hit(owned ? 'chord' : 'glitch', { volume: 0.7 });
      if (engine.placed() > 0 && over === 0)
        sound.hit('tick', { volume: 0.12, every: 0.09, speed: 0.8 + Math.random() * 0.5 });
      if (over > 6.5) {
        turn++;
        // Alone, it tells the story: the same word without the rule, and then with it.
        if (!chosen) {
          if (owned) word = WORDS[(turn >> 1) % WORDS.length] as string;
          owned = !owned;
          show();
        }
        start();
      }
      gl.bindBuffer(gl.ARRAY_BUFFER, walls);
      gl.bufferSubData(
        gl.ARRAY_BUFFER,
        0,
        new Float32Array(engine.memory.buffer, engine.walls(), total * 4),
      );
      gl.bindBuffer(gl.ARRAY_BUFFER, hands);
      gl.bufferSubData(
        gl.ARRAY_BUFFER,
        0,
        new Float32Array(engine.memory.buffer, engine.hands(), count * 4),
      );
      glow.begin();
      gl.enable(gl.DEPTH_TEST);
      gl.bindVertexArray(null);
      floorPaint.use({ view, time, owned: owned ? 1 : 0 });
      gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
      gl.bindVertexArray(forBlocks);
      blocks.use({ view, side, eye, over: Math.min(1, over) * (0.6 + 0.4 * Math.sin(time * 5)) });
      gl.drawArraysInstanced(gl.TRIANGLES, 0, 36, total);
      gl.enable(gl.BLEND);
      gl.blendFunc(gl.ONE, gl.ONE);
      gl.depthMask(false);
      gl.bindVertexArray(forHands);
      people.use({ view, high });
      gl.drawArrays(gl.POINTS, 0, count);
      gl.depthMask(true);
      gl.disable(gl.BLEND);
      glow.end({ bloom: 0.55, cut: 0.8, light: 1.25 });
    },
    facts() {
      const total = engine.total();
      return [
        {
          label: 'the counter says',
          value: `${Math.min(100, Math.round((engine.placed() / total) * 100))}%`,
        },
        { label: 'really built', value: `${Math.floor((engine.filled() / total) * 100)}%` },
        { label: 'blocks on top of others', value: many(engine.twice()) },
        { label: 'per step', value: String(clock) },
      ];
    },
    dispose: () => lose(gl),
  };
};
