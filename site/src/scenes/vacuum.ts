import { feed, Glow, lose, makeBuffer, openGL, Program, SCREEN } from '@kit/theatre/gl.ts';
import { Clock, type Control, type Create, load, many } from '@kit/theatre/scene.ts';

export const create: Create = async (canvas, { small, sound }) => {
  const gl = openGL(canvas);
  const engine = await load('vacuum');
  const most = small ? 2200 : 3000;
  engine.init(56, most, 4);
  const glow = new Glow(gl);
  const room = new Program(
    gl,
    SCREEN,
    `in vec2 uv; out vec4 o; uniform float sweep, time, rust; uniform vec2 size;
    void main(){ vec2 p = vec2(uv.x,1.-uv.y)*size; vec3 c = mix(vec3(.055,.030,.026),vec3(.010,.010,.016),smoothstep(0.,1.1,length((uv-vec2(.5,.62))*vec2(1.,1.25))));
      vec2 f = min(abs(p-vec2(7.,size.y*.42)),abs(p-vec2(93.,size.y*.42)));
      float a = length(p-vec2(7.,size.y*.42)), b = length(p-vec2(93.,size.y*.42)); c += vec3(1.,.42,.12)*(exp(-a*a*.05)+exp(-b*b*.05))*(sweep<0.?.55:.06);
      c += vec3(1.,.5,.2)*(smoothstep(.35,0.,abs(a-3.))+smoothstep(.35,0.,abs(b-3.)))*(sweep<0.?.5:.1);
      if(sweep>=0.){ float d = p.x-sweep; c *= .55; c += vec3(.35,.85,1.)*(exp(-d*d*.9)*1.5+.10*exp(-max(-d,0.)*.12)*step(d,0.)+.03*sin(p.y*3.+time*30.)*exp(-d*d*.1)); }
      o = vec4(c,1.); }`,
  );
  const things = new Program(
    gl,
    `layout(location=0) in vec3 a; layout(location=1) in vec2 b; uniform vec2 size; uniform float scale; out float life, color;
    void main(){ gl_Position = vec4(a.x/size.x*2.-1.,1.-a.y/size.y*2.,0.,1.); gl_PointSize = a.z*2.*scale; life = b.x; color = b.y; }`,
    `in float life, color; out vec4 o; uniform float still;
    void main(){ vec2 q = gl_PointCoord*2.-1.; float r = dot(q,q); if(r>1.) discard; vec3 n = vec3(q.x,-q.y,sqrt(1.-r)); float d = max(dot(n,normalize(vec3(-.45,.75,.6))),0.);
      vec3 c = color<.34 ? mix(vec3(1.,.36,.08),vec3(1.,.55,.16),color*3.) : color<.62 ? vec3(.98,.86,.66) : color<.84 ? vec3(.20,.66,.74) : vec3(.86,.16,.12);
      bool dead = life<0.; if(dead) c = vec3(.105,.105,.12)*(.8+color*.5);
      vec3 lit = c*(.13+.80*d); lit += (dead?vec3(.05):vec3(1.,.95,.9)*.75)*pow(max(dot(reflect(vec3(0.,0.,-1.),n),normalize(vec3(-.45,.75,.6))),0.),18.);
      if(!dead){ lit += c*.55*smoothstep(.55,0.,life)*(.6+.4*sin(life*40.)); lit += c*pow(r,3.)*.28; }
      if(still>.5&&!dead) lit = mix(lit,vec3(dot(lit,vec3(.33))),.72)*.55;
      o = vec4(lit,smoothstep(1.,.86,r)); }`,
  );
  const dust = new Program(
    gl,
    `layout(location=0) in vec4 a; uniform vec2 size; uniform float scale; out float life, color;
    void main(){ gl_Position = vec4(a.x/size.x*2.-1.,1.-a.y/size.y*2.,0.,1.); gl_PointSize = scale*(.25+a.z*.45); life = a.z; color = a.w; }`,
    `in float life, color; out vec4 o; void main(){ float r = length(gl_PointCoord-.5); vec3 c = color>1.5 ? vec3(.3,.8,1.)*.6 : mix(vec3(1.,.42,.1),vec3(1.,.85,.6),color); o = vec4(c*life*3.2*smoothstep(.5,0.,r),1.); }`,
  );
  const forThings = gl.createVertexArray();
  gl.bindVertexArray(forThings);
  const thingData = makeBuffer(gl, most * 20, gl.DYNAMIC_DRAW);
  feed(gl, 0, 3, { stride: 20 });
  feed(gl, 1, 2, { stride: 20, from: 12 });
  const forDust = gl.createVertexArray();
  gl.bindVertexArray(forDust);
  const dustData = makeBuffer(gl, 9000 * 16, gl.DYNAMIC_DRAW);
  feed(gl, 0, 4);

  let collector = true;
  let chosen = false;
  let party = small ? 240 : 230;
  let size: [number, number] = [100, 56];
  let scale = 1;
  let stops = 0;
  let waited = 0;
  let since = 0;
  const clock = new Clock();
  const controls: Control[] = [
    {
      kind: 'choice',
      id: 'who',
      label: 'Who cleans',
      value: 'collector',
      options: [
        { value: 'collector', label: 'A vacuum, from time to time' },
        { value: 'owner', label: 'Each owner, when they leave' },
      ],
    },
    {
      kind: 'dial',
      id: 'party',
      label: 'Things per second',
      value: party,
      min: 40,
      max: 600,
      step: 10,
    },
  ];
  const change = (value: boolean) => {
    collector = value;
    stops = 0;
    waited = 0;
    since = 0;
    engine.change();
    const [first] = controls;
    if (first && 'value' in first) first.value = value ? 'collector' : 'owner';
  };

  return {
    controls,
    resize(w, h) {
      glow.resize(w, h);
      size = [100, (100 * h) / w];
      scale = w / 100;
      // On a tall screen the world is tall too, so the pile has where to grow.
      engine.resize(size[1] * 0.9);
    },
    set(id, value) {
      if (id === 'party') party = Number(value);
      if (id === 'who') {
        chosen = true;
        change(value === 'collector');
      }
    },
    frame(time, dt, pointer) {
      const before = engine.sweep();
      const hand = pointer.idle
        ? [-99, 0, 0, 0, 0]
        : [
            pointer.x * 100,
            pointer.y * size[1],
            pointer.dx * 100,
            pointer.dy * size[1],
            pointer.down ? 1 : 0,
          ];
      clock.run(() => engine.step(dt, party, collector ? 1 : 0, small ? 0.45 : 0.27, ...hand));
      const sweep = engine.sweep();
      if (before < 0 && sweep >= 0) {
        stops++;
        sound.hit('vacuum', { volume: 0.7 });
      }
      if (sweep >= 0) waited += dt;
      since += dt;
      if (!chosen && ((collector && stops > 1 && sweep < 0) || (!collector && since > 12)))
        change(!collector);

      const count = engine.count();
      const motes = Math.min(9000, engine.motes());
      gl.bindBuffer(gl.ARRAY_BUFFER, thingData);
      gl.bufferSubData(
        gl.ARRAY_BUFFER,
        0,
        new Float32Array(engine.memory.buffer, engine.things(), count * 5),
      );
      gl.bindBuffer(gl.ARRAY_BUFFER, dustData);
      gl.bufferSubData(
        gl.ARRAY_BUFFER,
        0,
        new Float32Array(engine.memory.buffer, engine.dust(), motes * 4),
      );
      glow.begin();
      gl.bindVertexArray(null);
      room.use({ sweep, time, size, rust: collector ? 0 : 1 });
      gl.drawArrays(gl.TRIANGLES, 0, 3);
      gl.enable(gl.BLEND);
      gl.blendFunc(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA);
      gl.bindVertexArray(forThings);
      things.use({ size, scale, still: sweep >= 0 ? 1 : 0 });
      gl.drawArrays(gl.POINTS, 0, count);
      gl.blendFunc(gl.ONE, gl.ONE);
      gl.bindVertexArray(forDust);
      dust.use({ size, scale });
      gl.drawArrays(gl.POINTS, 0, motes);
      gl.disable(gl.BLEND);
      glow.end({ bloom: 0.5, cut: 0.75, light: 1.2 });
    },
    facts: () => [
      { label: 'forgotten on the floor', value: many(engine.garbage()) },
      { label: 'cleaned', value: many(engine.cleaned()) },
      { label: 'time that everybody waited', value: `${waited.toFixed(1)} s` },
      { label: 'per step', value: String(clock) },
    ],
    dispose: () => lose(gl),
  };
};
