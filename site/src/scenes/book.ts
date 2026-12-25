import { look, type V3 } from '@kit/theatre/camera.ts';
import { feed, Glow, lose, makeBuffer, openGL, Program } from '@kit/theatre/gl.ts';
import { Clock, type Create, load, many } from '@kit/theatre/scene.ts';

/** A page has this many letters across and down, and the wall this many pages across. */
const COLS = 64;
const ROWS = 44;
const PAGE = COLS * ROWS;
const ACROSS = 36;
/** The texture that holds the book, in reading order. */
const SPAN = 2048;
const MOST = 40000;
const WORDS = ['sancho', 'molino', 'dulcinea', 'libertad', 'loco', 'rocinante', 'gigante'];

const plainOf = (text: string) => text.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase();

/** Every letter that the book needs, in one picture of 16 across. */
function letters(gl: WebGL2RenderingContext, set: string[]) {
  const [w, h] = [32, 56];
  const canvas = document.createElement('canvas');
  canvas.width = w * 16;
  canvas.height = h * 8;
  const pen = canvas.getContext('2d');
  if (pen) {
    pen.font = '500 50px "JetBrains Mono Variable", monospace';
    pen.textAlign = 'center';
    pen.textBaseline = 'middle';
    pen.fillStyle = '#fff';
    for (const [k, letter] of set.entries())
      pen.fillText(letter, (k % 16) * w + w / 2, (k >> 4) * h + h * 0.52);
  }
  const texture = gl.createTexture();
  gl.bindTexture(gl.TEXTURE_2D, texture);
  gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, canvas);
  gl.generateMipmap(gl.TEXTURE_2D);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
  return texture;
}

export const create: Create = async (canvas, { small, sound }) => {
  const gl = openGL(canvas);
  await document.fonts.load('500 50px "JetBrains Mono Variable"').catch(() => {});
  const [engine, answer] = await Promise.all([load('book'), fetch('/scenes/quijote.txt')]);
  if (!answer.ok) throw new Error('The book did not arrive');
  const text = await answer.text();

  // Put the words in lines and the lines in pages, and remember where each letter went.
  const set = ['\0', ...new Set(text.replace(/\n/g, ' '))].slice(0, 128);
  const code = new Map(set.map((letter, k) => [letter, k]));
  const plain = new Uint8Array(text.length);
  const place = new Uint32Array(text.length);
  let row = 0;
  let col = 0;
  let from = 0;
  const base = plainOf(text);
  if (base.length !== text.length) throw new Error('The book has letters of two pieces');
  while (from < text.length) {
    if (text[from] === '\n') {
      plain[from] = 32;
      place[from] = row * COLS + Math.min(col, COLS - 1);
      from++;
      row++;
      col = 0;
      continue;
    }
    let to = from;
    while (to < text.length && text[to] !== ' ' && text[to] !== '\n') to++;
    if (col > 0 && col + (to - from) > COLS - 6) {
      row++;
      col = 0;
    }
    for (let k = from; k <= to && k < text.length && text[k] !== '\n'; k++) {
      plain[k] = base.charCodeAt(k) & 127;
      place[k] = row * COLS + Math.min(col++, COLS - 1);
    }
    from = text[to] === ' ' ? to + 1 : to;
  }
  const pages = Math.ceil((row + 1) / ROWS);
  const down = Math.ceil(pages / ACROSS);
  const tall = Math.ceil((pages * PAGE) / SPAN);
  const sheet = new Uint8Array(SPAN * tall);
  for (let k = 0; k < text.length; k++)
    if (text[k] !== '\n') sheet[place[k] as number] = code.get(text[k] as string) ?? 0;
  const at = engine.init(plain.length);
  new Uint8Array(engine.memory.buffer, at, plain.length).set(plain);

  const byteTexture = (data: Uint8Array) => {
    const texture = gl.createTexture();
    gl.bindTexture(gl.TEXTURE_2D, texture);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.R8, SPAN, tall, 0, gl.RED, gl.UNSIGNED_BYTE, data);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.NEAREST);
    return texture;
  };
  const marks = new Uint8Array(SPAN * tall);
  const [ink, lit] = [byteTexture(sheet), byteTexture(marks)];
  const atlas = letters(gl, set);

  // On the floor: a letter is 1 wide and 1.9 deep, and pages have a margin.
  const [pw, ph] = [COLS + 8, (ROWS + 5) * 1.9];
  const [width, depth] = [ACROSS * pw, down * ph];
  const where = (cell: number): [number, number] => {
    const page = Math.floor(cell / PAGE);
    const inside = cell % PAGE;
    return [
      (page % ACROSS) * pw + 4 + (inside % COLS) + 0.5 - width / 2,
      Math.floor(page / ACROSS) * ph + 4 + (Math.floor(inside / COLS) + 0.5) * 1.9 - depth / 2,
    ];
  };

  const glow = new Glow(gl);
  const paper = new Program(
    gl,
    `const vec2 q[4] = vec2[4](vec2(-1.,-1.),vec2(1.,-1.),vec2(-1.,1.),vec2(1.,1.)); uniform mat4 view; uniform vec2 size; out vec2 at;
    void main(){ vec2 p = q[gl_VertexID]*size*.75; at = p+size*.5; gl_Position = view*vec4(p.x,0.,p.y,1.); }`,
    `in vec2 at; out vec4 o; uniform sampler2D ink, lit, atlas; uniform vec2 size; uniform float time, pages; uniform vec3 eye;
    float hash(vec2 p){ return fract(sin(dot(p,vec2(12.98,78.23)))*43758.54); }
    void main(){ vec2 pd = vec2(${pw}.,${ph.toFixed(1)}); vec2 pg = floor(at/pd); vec2 l = at-pg*pd-vec2(4.); vec3 c = vec3(.004,.004,.006);
      float page = pg.y*${ACROSS}.+pg.x; vec2 w = fwidth(at); float far = max(w.x,w.y/1.9);
      if(pg.x>=0.&&pg.x<${ACROSS}.&&page>=0.&&page<pages){
        vec2 e = min(at-pg*pd-1.,pd-1.-(at-pg*pd)); float sheet = smoothstep(0.,w.x+.01,min(e.x,e.y)); c = mix(c,vec3(.030,.024,.021)*(.85+.3*hash(pg)),sheet);
        vec2 g = vec2(l.x,l.y/1.9); vec2 id = floor(g); 
        if(id.x>=0.&&id.y>=0.&&id.x<${COLS}.&&id.y<${ROWS}.){
          int k = int(page)*${PAGE}+int(id.y)*${COLS}+int(id.x); ivec2 t = ivec2(k%${SPAN},k/${SPAN}); float a = floor(texelFetch(ink,t,0).r*255.+.5); float hot = texelFetch(lit,t,0).r;
          vec2 f = fract(g); float s = 0.;
          if(a>.5){ vec2 u = (vec2(mod(a,16.),floor(a/16.))+f)/vec2(16.,8.); float glyph = textureGrad(atlas,u,dFdx(g)/vec2(16.,8.),dFdy(g)/vec2(16.,8.)).a;
            float block = step(.22,f.y)*step(f.y,.80)*.34; s = mix(glyph,block,smoothstep(.35,.9,far)); }
          c += vec3(.95,.82,.66)*s*mix(.42,.30,smoothstep(.4,1.5,far));
          c = mix(c,vec3(3.2,1.05,.22)*(mix(.12,.9,smoothstep(.2,1.,far))+s*1.1),hot*.9); } }
      float d = length(vec3(at.x-size.x*.5,0.,at.y-size.y*.5)-eye); o = vec4(c*exp(-d*d/(size.x*size.x*1.5)),1.); }`,
  );
  const beams = new Program(
    gl,
    `layout(location=0) in vec3 a; uniform mat4 view; uniform vec3 eye, right; uniform float age, tall, thick; out float v, u;
    void main(){ int k = gl_VertexID; float x = (k==1||k==2||k==4)?1.:-1.; float y = (k==2||k==4||k==5)?1.:0.;
      float t = clamp(age*1.5-a.z*1.1,0.,1.); float h = tall*(1.-pow(1.-t,3.))*(.45+.55*fract(a.z*91.7)); vec3 p = vec3(a.x,y*h,a.y)+right*x*thick*clamp(length(vec3(a.x,0.,a.y)-eye)*.0008,.12,6.);
      v = y; u = x; gl_Position = view*vec4(p,1.); }`,
    `in float v, u; out vec4 o; uniform float strong; void main(){ o = vec4(vec3(1.,.36,.08)*(1.-v)*(1.-v)*(1.-u*u)*strong,1.); }`,
  );
  const data = makeBuffer(gl, MOST * 12, gl.DYNAMIC_DRAW);
  const vao = gl.createVertexArray();
  gl.bindVertexArray(vao);
  feed(gl, 0, 3, { each: 1 });

  let word = WORDS[0] as string;
  let hits = 0;
  let age = 0;
  let turn = 0;
  let chosen = false;
  let aspect = 1;
  let ms = 0;
  let list = new Uint32Array(0);
  /** From 1, the whole book, to 0, one line. */
  let height = 1;
  let wanted = 1;
  const center = { x: 0, z: 0, tx: 0, tz: 0 };
  const clock = new Clock();
  const controls: import('@kit/theatre/scene.ts').Control[] = [
    { kind: 'text', id: 'word', label: 'Look for', value: word, max: 24 },
    { kind: 'action', id: 'read', label: 'Read one of them' },
    { kind: 'action', id: 'all', label: 'See all the book' },
  ];
  let upload = true;
  const search = () => {
    const needle = [...plainOf(word)].map((letter) => letter.charCodeAt(0) & 127).slice(0, 64);
    new Uint8Array(engine.memory.buffer, engine.needle(), needle.length).set(needle);
    clock.clear();
    for (let k = 0; k < 7; k++) clock.run(() => engine.search(needle.length));
    ms = clock.ms;
    for (const start of list)
      for (let k = 0; k < 64 && start + k < place.length; k++)
        marks[place[start + k] as number] = 0;
    hits = engine.search(needle.length);
    list = new Uint32Array(engine.memory.buffer, engine.hits(), hits).slice();
    const every = Math.max(1, hits / MOST);
    const shown = Math.min(hits, MOST);
    const points = new Float32Array(shown * 3);
    for (const start of list)
      for (let k = 0; k < needle.length; k++) marks[place[start + k] as number] = 255;
    for (let k = 0; k < shown; k++) {
      const cell = place[list[Math.floor(k * every)] as number] as number;
      points.set([...where(cell), cell / (pages * PAGE)], k * 3);
    }
    gl.bindBuffer(gl.ARRAY_BUFFER, data);
    gl.bufferSubData(gl.ARRAY_BUFFER, 0, points);
    upload = true;
    age = 0;
    if (hits) sound.hit('sweep', { volume: 0.5, every: 0.3 });
  };
  const visit = () => {
    if (!hits) return;
    const cell = place[list[Math.floor(Math.random() * hits)] as number] as number;
    [center.tx, center.tz] = where(cell);
    wanted = 0;
  };
  const leave = () => {
    wanted = 1;
    center.tx = 0;
    center.tz = 0;
  };
  search();

  return {
    controls,
    resize(w, h) {
      aspect = w / h;
      glow.resize(w, h);
    },
    set(id, value) {
      if (id === 'word') {
        word = String(value);
        chosen = true;
        search();
      }
      if (id === 'read') {
        chosen = true;
        visit();
      }
      if (id === 'all') {
        chosen = true;
        leave();
      }
    },
    frame(time, dt, pointer) {
      age += dt;
      if (!chosen && pointer.idle) {
        // Alone: a word, then one of its lines, then another word.
        const step = Math.floor(time / 7);
        if (step !== turn) {
          turn = step;
          if (turn % 2) visit();
          else {
            leave();
            word = WORDS[(turn / 2) % WORDS.length] as string;
            const [first] = controls;
            if (first && 'value' in first) first.value = word;
            search();
          }
        }
      }
      if (pointer.wheel) {
        chosen = true;
        wanted = Math.min(1, Math.max(0, wanted + pointer.wheel * 0.0006));
      }
      height += (wanted - height) * Math.min(1, dt * 1.9);
      const k = Math.min(1, dt * 2.6);
      center.x += (center.tx - center.x) * k;
      center.z += (center.tz - center.z) * k;
      // Each step of the wheel is the same proportion, from a line to the whole book.
      const up = 38 * (width / 38 / 1.28) ** height * Math.max(1, 1.45 / aspect);
      if (pointer.down) {
        center.tx -= pointer.dx * up * 1.6 * aspect;
        center.tz -= pointer.dy * up * 1.6;
        center.tx = Math.max(-width / 2, Math.min(width / 2, center.tx));
        center.tz = Math.max(-depth / 2, Math.min(depth / 2, center.tz));
        chosen = true;
      }
      const sway = Math.sin(time * 0.11) * 0.5 * height;
      const eye: V3 = [
        center.x + Math.sin(sway) * up * 0.5,
        up * (0.8 + 0.2 * (1 - height)),
        center.z + Math.cos(sway) * up * (0.32 + 0.24 * height),
      ];
      const camera = look(
        eye,
        [center.x, 0, center.z + up * 0.04 * height],
        0.75,
        aspect,
        1,
        width * 6,
      );
      if (upload) {
        upload = false;
        gl.bindTexture(gl.TEXTURE_2D, lit);
        gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, 0, SPAN, tall, gl.RED, gl.UNSIGNED_BYTE, marks);
      }
      const { view, right } = camera;
      glow.begin();
      gl.bindVertexArray(null);
      paper.use({ view, size: [width, depth], time, pages, eye }, { ink, lit, atlas });
      gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
      gl.enable(gl.BLEND);
      gl.blendFunc(gl.ONE, gl.ONE);
      gl.bindVertexArray(vao);
      const shown = Math.min(hits, MOST);
      beams.use({
        view,
        eye,
        right,
        age,
        tall: up * 0.13 * height,
        thick: small ? 1.6 : 1,
        strong: Math.min(1.5, 0.35 + 26 / Math.sqrt(shown + 1)) * (0.25 + 0.75 * height),
      });
      gl.drawArraysInstanced(gl.TRIANGLES, 0, 6, shown);
      gl.disable(gl.BLEND);
      glow.end({ bloom: 0.55, cut: 0.7, light: 1.3 });
    },
    facts: () => [
      { label: `times in ${many(text.length)} letters`, value: many(hits) },
      { label: 'to read all the book', value: `${ms.toFixed(2)} ms` },
    ],
    dispose: () => lose(gl),
  };
};
