import { look, type V3 } from '@kit/theatre/camera.ts';
import { feed, Glow, lose, makeBuffer, openGL, Program, SCREEN } from '@kit/theatre/gl.ts';
import { Clock, type Create, load, many } from '@kit/theatre/scene.ts';

const SKY = `uniform float hour; float hash(vec2 p){ return fract(sin(dot(p,vec2(12.98,78.23)))*43758.54); }
  float noise(vec2 p){ vec2 i = floor(p), f = fract(p); f = f*f*(3.-2.*f); return mix(mix(hash(i),hash(i+vec2(1.,0.)),f.x),mix(hash(i+vec2(0.,1.)),hash(i+vec2(1.,1.)),f.x),f.y); }
  float fbm(vec2 p){ float s = 0., a = .5; for(int k=0;k<5;k++){ s += a*noise(p); p = p*2.03+7.1; a *= .5; } return s; }
  vec3 sky(vec3 d){ float h = max(d.y,0.); vec3 sun = normalize(vec3(-.30,.075-hour*.03,-1.)); float s = max(dot(d,sun),0.);
    vec3 low = mix(vec3(1.25,.56,.20),vec3(.95,.30,.14),hour), mid = mix(vec3(.66,.36,.40),vec3(.42,.20,.32),hour), top = mix(vec3(.13,.20,.38),vec3(.05,.08,.20),hour);
    vec3 c = mix(low,mid,smoothstep(0.,.20,h)); c = mix(c,top,smoothstep(.10,.62,h));
    float cloud = smoothstep(.50,.78,fbm(vec2(d.x/(h+.16)*1.5,1./(h+.16)*1.1)+3.)); c = mix(c,mix(vec3(1.5,.62,.28),vec3(.34,.20,.32),smoothstep(0.,.42,h)),cloud*.55*smoothstep(.01,.10,h));
    return c+vec3(1.6,.85,.35)*(pow(s,34.)*.5+pow(s,2600.)*16.); }`;

export const create: Create = async (canvas, { small, sound }) => {
  const gl = openGL(canvas);
  const engine = await load('flock');
  let count = small ? 8000 : 24000;
  engine.init(count, 3);
  const glow = new Glow(gl);
  const back = new Program(
    gl,
    SCREEN,
    `in vec2 uv; out vec4 o; uniform vec3 eye, right, up, ahead; uniform vec2 lens; uniform float time; ${SKY}
    float land(float x){ return .018+.030*fbm(vec2(x*2.6+4.,1.))+.010*noise(vec2(x*34.,2.))+.004*noise(vec2(x*190.,3.)); }
    void main(){ vec3 d = normalize(ahead+right*(uv.x*2.-1.)*lens.x+up*(uv.y*2.-1.)*lens.y); float x = d.x/abs(d.z); vec3 c;
      float shore = -.012; float y = d.y/abs(d.z);
      if(y>shore){ c = sky(d); float l = land(x); c = mix(c,vec3(.020,.012,.022),smoothstep(l+.0015,l-.0005,y)); c += vec3(.55,.20,.08)*exp(-abs(y-l)*60.)*.10; }
      else { float t = (shore-y); float far = 1./(t+.02); vec2 p = vec2(x*far*5.,far*3.+time*.12);
        float w = (noise(p*vec2(.7,2.6))-.5)*.030+(noise(p*vec2(2.1,7.)+time*.3)-.5)*.018; vec3 r = normalize(vec3(d.x+w*.6,abs(d.y)+w+.012,d.z)); float m = (2.*shore-y)+w*1.4;
        c = sky(r)*.62; float l = land(x+w*.4); c = mix(c,vec3(.016,.010,.020),smoothstep(l+.006,l-.004,-(y-2.*shore)+w*.8)); c = mix(c,vec3(.03,.035,.06),smoothstep(.05,.62,t)*.72); }
      o = vec4(c*.62,1.); }`,
  );
  const birds = new Program(
    gl,
    `layout(location=0) in vec4 a; layout(location=1) in vec4 b; uniform mat4 view; uniform vec3 eye; uniform float mirror, size, time; out float far, scared, edge;
    void main(){ vec3 f = normalize(b.xyz), s = normalize(cross(f,vec3(0.,1.,0.))+1e-4), u = cross(s,f); int k = gl_VertexID; float flap = sin(b.w)*.75+.18;
      // Two wings, and a small body between them.
      vec3 p = k==0?f*.55:k==1?-f*.40:k==2?s*1.15*cos(flap)+u*1.15*sin(flap)-f*.28:k==3?f*.55:k==4?-s*1.15*cos(flap)+u*1.15*sin(flap)-f*.28:-f*.40;
      vec3 at = a.xyz+p*size; scared = a.w; edge = k==2||k==4?1.:0.;
      if(mirror>.5){ at.y = -at.y-.05+sin(at.x*40.+time*2.)*.006; } far = length(at-eye); gl_Position = view*vec4(at,1.); }`,
    `in float far, scared, edge; out vec4 o; uniform float mirror; void main(){ float k = clamp((far-1.8)/4.2,0.,1.); vec3 c = mix(vec3(.018,.010,.020),vec3(.34,.16,.14),k*.75);
      c += vec3(.55,.18,.05)*scared*.55*edge; o = vec4(c,mix(.92,.45,k)*mix(1.,.34,mirror)); }`,
  );
  const data = makeBuffer(gl, count * 32, gl.DYNAMIC_DRAW);
  const vao = gl.createVertexArray();
  gl.bindVertexArray(vao);
  feed(gl, 0, 4, { stride: 32, each: 1 });
  feed(gl, 1, 4, { stride: 32, from: 16, each: 1 });

  let order = 1;
  let hour = 0.35;
  let aspect = 1;
  let hawk = 0;
  const clock = new Clock();

  return {
    controls: [
      {
        kind: 'dial',
        id: 'order',
        label: 'How much they copy others',
        value: order,
        min: 0,
        max: 2,
        step: 0.05,
      },
      { kind: 'dial', id: 'hour', label: 'The hour', value: hour, min: 0, max: 1, step: 0.05 },
    ],
    resize(w, h) {
      aspect = w / h;
      glow.resize(w, h);
    },
    set(id, value) {
      if (id === 'order') order = Number(value);
      if (id === 'hour') hour = Number(value);
    },
    frame(time, dt, pointer) {
      const back_ = 3.3 * Math.max(1, 1.35 / aspect);
      const eye: V3 = [Math.sin(time * 0.05) * 0.35, 0.34, back_];
      const camera = look(eye, [Math.sin(time * 0.05) * 0.1, 0.74, 0], 0.62, aspect, 0.05, 40);
      let d = camera.ray(pointer.x, pointer.y);
      let want = pointer.idle ? 0 : pointer.down ? 1 : 0.32;
      if (pointer.idle) {
        // Without visitors the hawk comes from time to time.
        const t = time % 13;
        if (t > 8.5 && t < 11) {
          want = 0.8;
          d = camera.ray(-0.1 + (t - 8.5) * 0.5, 0.25 + Math.sin(time) * 0.12);
        }
      }
      if (pointer.pressed) sound.hit('wings', { volume: 0.9, every: 0.5 });
      hawk += (want - hawk) * Math.min(1, dt * 7);
      clock.run(() =>
        engine.step(Math.min(dt, 0.033), ...eye, ...d, hawk > 0.04 ? hawk : 0, order),
      );
      gl.bindBuffer(gl.ARRAY_BUFFER, data);
      gl.bufferSubData(
        gl.ARRAY_BUFFER,
        0,
        new Float32Array(engine.memory.buffer, engine.birds(), count * 8),
      );
      // A slow machine gets a smaller flock instead of a slow one.
      if (clock.ms > 11 && time > 2 && count > 4000) {
        count = Math.round(count * 0.8);
        engine.keep(count);
        clock.clear();
      }
      const { right, up, ahead, lens, view } = camera;
      glow.begin();
      gl.bindVertexArray(null);
      back.use({ eye, right, up, ahead, lens, time, hour });
      gl.drawArrays(gl.TRIANGLES, 0, 3);
      gl.enable(gl.BLEND);
      gl.blendFunc(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA);
      gl.bindVertexArray(vao);
      for (const mirror of [1, 0]) {
        birds.use({ view, eye, mirror, time, size: small ? 0.0125 : 0.0098 });
        gl.drawArraysInstanced(gl.TRIANGLES, 0, 6, count);
      }
      gl.disable(gl.BLEND);
      glow.end({ bloom: 0.4, cut: 0.95, light: 1.1 });
    },
    facts: () => [
      { label: 'birds, and nobody leads', value: many(count) },
      { label: 'to write the next sky', value: String(clock) },
    ],
    dispose: () => lose(gl),
  };
};
