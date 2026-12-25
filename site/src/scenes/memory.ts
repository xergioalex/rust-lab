import {
  feed,
  Glow,
  lose,
  makeBuffer,
  makeTexture,
  openGL,
  Program,
  SCREEN,
} from '@kit/theatre/gl.ts';
import { Clock, type Create, load, many } from '@kit/theatre/scene.ts';

const WIDE = 176;
const HIGH = 100;
const BOX = [WIDE / 2 - 24, HIGH / 2 - 13, WIDE / 2 + 24, HIGH / 2 + 11] as const;
/** Two different words on the same wall, one for each language. */
const REFUSED = 'index out of bounds: the len is 1152 but the index is';
/** With this part of the wall broken, everything falls. */
const LIMIT = 0.42;

/** The letters of a keyboard, in one picture. */
function letters(gl: WebGL2RenderingContext) {
  const [w, h] = [48, 72];
  const canvas = document.createElement('canvas');
  canvas.width = w * 16;
  canvas.height = h * 6;
  const pen = canvas.getContext('2d');
  if (pen) {
    pen.font = '700 56px "JetBrains Mono Variable", monospace';
    pen.textAlign = 'center';
    pen.textBaseline = 'middle';
    pen.fillStyle = '#fff';
    for (let k = 0; k < 95; k++)
      pen.fillText(String.fromCharCode(32 + k), (k % 16) * w + w / 2, (k >> 4) * h + h * 0.52);
  }
  return picture(gl, canvas);
}

function picture(gl: WebGL2RenderingContext, canvas: HTMLCanvasElement, old?: WebGLTexture) {
  const texture = old ?? gl.createTexture();
  gl.bindTexture(gl.TEXTURE_2D, texture);
  gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, true);
  gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, canvas);
  gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, false);
  gl.generateMipmap(gl.TEXTURE_2D);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
  return texture;
}

export const create: Create = async (canvas, { sound }) => {
  const gl = openGL(canvas);
  await document.fonts.load('700 56px "JetBrains Mono Variable"').catch(() => {});
  const engine = await load('memory');
  engine.init(5);
  const glow = new Glow(gl);
  const cells = makeTexture(gl, WIDE, HIGH, gl.RGBA8, gl.UNSIGNED_BYTE, gl.NEAREST);
  const atlas = letters(gl);
  const board = document.createElement('canvas');
  board.width = 1600;
  board.height = 200;
  const pen = board.getContext('2d');
  let said = '';
  const say = (text: string, size: number) => {
    if (!pen || said === text) return;
    said = text;
    pen.clearRect(0, 0, 1600, 200);
    pen.font = `800 ${size}px "JetBrains Mono Variable", monospace`;
    pen.textAlign = 'center';
    pen.textBaseline = 'middle';
    pen.fillStyle = '#fff';
    pen.fillText(text, 800, 104, 1560);
    picture(gl, board, message);
  };
  const message = picture(gl, board);

  /** The wall leans: the shader follows the eye of each pixel to it. */
  const CAMERA = `uniform vec2 lean, zoom; uniform float shake;
    vec2 onWall(vec2 p){ vec2 q = p*zoom; float d = 1.+q.x*lean.x+q.y*lean.y; return q*d+vec2(.5); }`;
  const wall = new Program(
    gl,
    SCREEN,
    `in vec2 uv; out vec4 o; uniform sampler2D cells, atlas, board; uniform float time, flash, crash, shown, checked; uniform vec4 box; uniform vec2 hand; ${CAMERA}
    float hash(vec2 p){ return fract(sin(dot(p,vec2(12.98,78.23)))*43758.54); }
    vec3 tint(float k){ return .5+.5*cos(6.283*(k*.37+vec3(.02,.36,.66))); }
    void main(){ vec2 p = vec2(uv.x,1.-uv.y)-.5;
      if(crash>0.){ float row = floor(uv.y*46.); p.x += (hash(vec2(row,floor(time*18.)))-.5)*.14*crash*step(.62,hash(vec2(row,floor(time*9.)+3.))); }
      vec2 w = onWall(p)*vec2(${WIDE}.,${HIGH}.); vec2 id = floor(w); vec2 f = w-id; vec3 c = vec3(0.);
      if(id.x>=0.&&id.y>=0.&&id.x<${WIDE}.&&id.y<${HIGH}.){
        vec4 cell = texelFetch(cells,ivec2(id),0); float letter = floor(cell.r*255.+.5)-32.; float heat = cell.g, bad = cell.b; float owner = floor(cell.a*255.+.5);
        vec2 a = vec2(mod(letter,16.),floor(letter/16.)); vec2 g = (a+vec2(f.x*.86+.07,f.y))/vec2(16.,6.);
        float ink = textureGrad(atlas,g,dFdx(w)*vec2(.86/16.,0.),dFdy(w)*vec2(0.,1./6.)).a;
        bool mine = owner<.5; vec3 base = mine ? vec3(1.,.62,.30)*.42 : mix(vec3(.55,.60,.68),tint(owner/8.),.55)*(.20+.05*sin(time*.7+owner*2.+id.x*.05));
        float flick = .55+.45*hash(id+floor(time*14.));
        vec3 broken = mix(vec3(1.,.08,.03),vec3(1.,.55,.10),hash(id*1.7))*flick;
        c = mix(base,broken*.95,step(.5,bad))*ink; c += (mine?vec3(1.,.55,.2):vec3(1.,.25,.08))*heat*(ink*2.6+.22);
        c += vec3(.35,.02,.01)*step(.5,bad)*.35;
        c += (mine?vec3(.055,.026,.010):vec3(0.));
      }
      vec2 lo = box.xy-w, hi = w-box.zw; float d = max(max(lo.x,hi.x),max(lo.y,hi.y)*1.); float line = smoothstep(.55,0.,abs(d));
      c += vec3(1.,.42,.12)*(line*(.9+flash*5.*checked)+exp(-abs(d)*.55)*(.10+flash*.9*checked));
      c += vec3(1.,.8,.5)*.05*exp(-length((w-hand)*vec2(1.,1.4))*.12);
      // The answer of the compiler, or the last words of the program.
      vec2 m = crash>0. ? (vec2(uv.x,1.-uv.y)-vec2(.5,.47))*vec2(1.35,6.2*1.35*.56)+.5 : (w-vec2(${WIDE / 2}.,box.w+5.6))/vec2(82.,10.2)+.5;
      if(all(greaterThan(m,vec2(0.)))&&all(lessThan(m,vec2(1.)))){ float t = texture(board,m).a*shown; c = mix(c,crash>0.?vec3(1.25,1.15,1.05):vec3(3.4,1.5,.55),t); c *= 1.; }
      else if(crash>0.) c = mix(c,vec3(.55,.02,.012)*(.05+.35*dot(c,vec3(.5))),.86*crash);
      o = vec4(c,1.); }`,
  );
  const sparks = new Program(
    gl,
    `layout(location=0) in vec4 s; uniform float high; ${CAMERA} out float life; out float kind;
    void main(){ vec2 q = s.xy/vec2(${WIDE}.,${HIGH}.)-.5; vec2 p = q; for(int k=0;k<5;k++) p = q/(1.+p.x*lean.x+p.y*lean.y); p /= zoom;
      gl_Position = vec4(p.x*2.,-p.y*2.,0.,1.); life = s.z; kind = s.w; gl_PointSize = high*.0065*(1.+s.z); }`,
    `in float life, kind; out vec4 o; void main(){ float r = length(gl_PointCoord-.5); o = vec4(mix(vec3(1.,.66,.28),vec3(1.,.13,.05),kind)*min(life*3.,2.6)*smoothstep(.5,.05,r),1.); }`,
  );
  const dust = makeBuffer(gl, 6000 * 16, gl.DYNAMIC_DRAW);
  const vao = gl.createVertexArray();
  gl.bindVertexArray(vao);
  feed(gl, 0, 4);

  let checked = false;
  let chosen = false;
  let reach = 3;
  let high = 1;
  let zoom: [number, number] = [1, 1];
  let crash = 0;
  let shown = 0;
  let started = 0;
  const lean: [number, number] = [0, 0];
  const clock = new Clock();
  const pen_ = { x: WIDE / 2, y: HIGH / 2 };
  const controls: import('@kit/theatre/scene.ts').Control[] = [
    {
      kind: 'choice',
      id: 'checked',
      label: 'Who checks where you write?',
      value: 'nobody',
      options: [
        { value: 'nobody', label: 'Nobody, as in C' },
        { value: 'rust', label: 'Rust' },
      ],
    },
    { kind: 'dial', id: 'reach', label: 'Your pen', value: reach, min: 1, max: 8, step: 1 },
    { kind: 'action', id: 'repair', label: 'Restore the memory' },
  ];
  const repair = () => {
    engine.repair();
    crash = 0;
    shown = 0;
    started = 0;
  };

  return {
    controls,
    resize(w, h) {
      high = h;
      glow.resize(w, h);
      // The box always fits, also on a phone.
      const wide = w / h;
      const span = Math.min(1, Math.max(0.36, wide / 1.55));
      zoom = [span * 0.93, Math.min(0.96, (span * 0.93 * WIDE * 0.52) / (wide * HIGH))];
    },
    set(id, value) {
      if (id === 'checked') {
        checked = value === 'rust';
        chosen = true;
        repair();
      }
      if (id === 'reach') reach = Number(value);
      if (id === 'repair') repair();
    },
    frame(time, dt, pointer) {
      const target: [number, number] = pointer.idle
        ? [Math.sin(time * 0.23) * 0.22, Math.cos(time * 0.19) * 0.12 - 0.1]
        : [(pointer.x - 0.5) * 0.5, (pointer.y - 0.5) * 0.36 - 0.06];
      for (const k of [0, 1] as const) lean[k] += (target[k] - lean[k]) * Math.min(1, dt * 2.5);
      started += dt;
      const total = WIDE * HIGH - 1152;
      const lost = engine.broken() / total;
      let writing = pointer.down && crash === 0;
      const p = [(pointer.x - 0.5) * zoom[0], (pointer.y - 0.5) * zoom[1]] as const;
      const d = 1 + p[0] * lean[0] + p[1] * lean[1];
      let x = (p[0] * d + 0.5) * WIDE;
      let y = (p[1] * d + 0.5) * HIGH;
      if (pointer.idle && crash === 0) {
        // Alone, the pen writes a line that is each time longer than its box.
        const t = started * 0.55;
        x = WIDE / 2 + Math.sin(t * 2.1) * (12 + Math.min(70, t * 7));
        y = HIGH / 2 - 1 + Math.sin(t * 1.37) * (5 + Math.min(38, t * 3.4));
        writing = started > 0.6;
      }
      pen_.x = x;
      pen_.y = y;
      const refused = engine.refused();
      const broken = engine.broken();
      clock.run(() => {
        if (writing) engine.put(x, y, reach, checked ? 1 : 0);
        engine.step(dt, crash > 0 ? 6 : 0.55 + lost * 5);
      });
      if (engine.refused() > refused) {
        const index = Math.round(Math.max(0, y)) * WIDE + Math.round(Math.max(0, x));
        if (shown < 0.35) say(`${REFUSED} ${many(index).replace(',', '')}`, 46);
        shown = 1;
        sound.hit('shield', { volume: 0.5, every: 0.16 });
      }
      if (engine.broken() > broken + 6) sound.hit('glitch', { volume: 0.35, every: 0.2 });
      if (!checked && lost > LIMIT && crash === 0) {
        crash = 0.001;
        say('Segmentation fault (core dumped)', 74);
        sound.hit('boom', { volume: 0.9 });
      }
      if (crash > 0) {
        crash = Math.min(1, crash + dt * 3);
        shown += dt;
        if (shown > 5.4) {
          repair();
          // The visit that nobody drives shows the two answers.
          if (!chosen) checked = true;
        }
      } else {
        shown = Math.max(0, shown - dt * 0.45);
        if (!chosen && checked && started > 17) {
          checked = false;
          repair();
        }
      }
      const first = controls[0];
      if (first && 'value' in first) first.value = checked ? 'rust' : 'nobody';

      gl.bindTexture(gl.TEXTURE_2D, cells);
      gl.texSubImage2D(
        gl.TEXTURE_2D,
        0,
        0,
        0,
        WIDE,
        HIGH,
        gl.RGBA,
        gl.UNSIGNED_BYTE,
        new Uint8Array(engine.memory.buffer, engine.cells(), WIDE * HIGH * 4),
      );
      glow.begin();
      gl.bindVertexArray(null);
      wall.use(
        {
          time,
          lean,
          zoom,
          box: BOX,
          flash: engine.flash(),
          crash,
          checked: checked ? 1 : 0,
          shown: Math.min(1, crash > 0 ? 1 : shown * 2.4),
          hand: [pen_.x, pen_.y],
        },
        { cells, atlas, board: message },
      );
      gl.drawArrays(gl.TRIANGLES, 0, 3);
      const alive = engine.alive();
      if (alive) {
        gl.bindVertexArray(vao);
        gl.bindBuffer(gl.ARRAY_BUFFER, dust);
        gl.bufferSubData(
          gl.ARRAY_BUFFER,
          0,
          new Float32Array(engine.memory.buffer, engine.sparks(), alive * 4),
        );
        gl.enable(gl.BLEND);
        gl.blendFunc(gl.ONE, gl.ONE);
        sparks.use({ high, lean, zoom });
        gl.drawArrays(gl.POINTS, 0, alive);
        gl.disable(gl.BLEND);
      }
      glow.end({ bloom: 0.7, cut: 0.45, light: 1.2 });
    },
    facts: () => [
      { label: 'letters of others, broken', value: many(engine.broken()) },
      { label: 'writes refused', value: many(engine.refused()) },
      { label: 'per step', value: String(clock) },
    ],
    dispose: () => lose(gl),
  };
};
