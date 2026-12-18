// The hero's light (`backdrop.ts`): a shaft of light falling from above the
// top of the page onto the demo, dust drifting in it, over a near black of the
// preset's hue. One pass at the canvas's size:
//
// - the shaft: a cone from a source just above the top, its rays an angular
//   noise that slides slowly, brighter near the source and fading with
//   distance, a bloom where it starts;
// - the dust: three layers of motes (far, mid, near), each a sparse cell
//   grid drifting down and swaying, the near ones larger, softer and faster,
//   lit mostly where the shaft is, each twinkling at its own pace;
// - a film grain, still, so the dark gradients have no bands.
//
// The entrance: a charge, then a burst from the top. For `CHARGE` seconds
// only the light at the top edge gathers, softly and ever quicker. Then it
// lets go: a brief glow, then a halo (the light flaring wide across the top
// and a fan of streaks shot out of the source), and a dense
// spray of sparks pours down from behind the header in a cone, streaked along
// their flight while fast, slowing as they spread, their front rolling down
// the page as a cloud and fading into the drifting dust over about four
// seconds (`burst`). The shaft reaches down from the source and brightens
// meanwhile.
//
// The hand: the dust near it is pushed away from it and along its path, and
// settles back as it leaves. The light itself stays where it is.

import { fromOklab, linearToSrgb, linkPrograms, type Nebula, type Rgb } from './nebula';

const VERTEX = `#version 300 es
in vec2 a;
void main() { gl_Position = vec4(a, 0.0, 1.0); }`;

const FRAGMENT = `#version 300 es
precision highp float;
out vec4 color;
uniform vec2 uRes;
uniform float uPoint;
uniform float uTime;
uniform float uIntro;
uniform vec2 uHand;
uniform float uHandOn;
uniform vec2 uHandV;
uniform vec3 uDeep;
uniform vec3 uBeam;
uniform vec3 uCore;
uniform vec3 uSpark;
// The charge before the burst (s): \`CHARGE\` in the script.
const float CHARGE = 0.7;

float hash(vec2 p) {
  vec3 q = fract(vec3(p.xyx) * 0.1031);
  q += dot(q, q.yzx + 33.33);
  return fract((q.x + q.y) * q.z);
}
float noise(vec2 p) {
  vec2 i = floor(p), f = fract(p);
  vec2 u = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), u.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), u.x), u.y);
}

// The hand's push on the dust at p (height units): away from it, and along its path.
vec2 push(vec2 p, float depth) {
  vec2 d = p - uHand;
  float near = exp(-dot(d, d) / 0.03) * uHandOn;
  return (normalize(d + 1e-5) * 0.06 + uHandV * 0.05) * near * depth;
}

// One layer of dust: cells of \`cell\` CSS pixels, one in \`density\` holding a
// mote \`size\` pixels wide, falling \`fall\` cells a second.
float dust(vec2 px, vec2 p, float cell, float density, float size, float fall, float depth, float seed, out float spark) {
  px -= push(p, depth) * uRes.y / uPoint;
  vec2 q = px / cell;
  q.y += uTime * fall;
  q.x += sin(uTime * 0.21 + q.y * 0.37 + seed) * 0.35;
  vec2 c = floor(q), f = fract(q);
  float h = hash(c + seed);
  spark = step(0.9, hash(c + seed + 5.3));
  if (h > density) return 0.0;
  vec2 at = 0.3 + 0.4 * vec2(hash(c + seed + 1.7), hash(c + seed + 9.1));
  float s = size * (0.5 + hash(c + seed + 3.3)) / cell;
  float m = smoothstep(s, s * 0.15, length(f - at));
  float twinkle = 0.55 + 0.45 * sin(uTime * (0.6 + 1.6 * h / density) + h * 60.0);
  return m * twinkle;
}

// The spray's density where its sparks end up (q, height units from the
// source): a cone below it, fullest along its axis and toward its front.
float haze(vec2 q) {
  float r = length(q);
  float a = atan(q.x, -q.y);
  return (exp(-a * a / (2.0 * 0.3 * 0.3)) * 0.7 + exp(-a * a / (2.0 * 0.12 * 0.12)) * 0.3)
    * smoothstep(0.05, 0.5, r) * smoothstep(1.8, 0.8, r) * (0.3 + 0.7 * smoothstep(0.3, 1.0, r));
}

// One layer of the burst at p (height units): sparks poured down from the
// source. Each sits in a cell of \`cell\` (height units, where it ends up)
// of a cone below the source, seen through a scale that grows from almost
// nothing to 1 at \`rate\` (1/s): so each spark flies straight out of the
// source, the far ones faster, fast at first and slowing, streaked along its
// flight while fast. The cone is densest toward its front, which rolls down
// the page as a cloud.
float burst(vec2 p, vec2 src, float tb, float cell, float rate, float density, float size, float seed, out float spark) {
  float k = exp(-tb * rate);
  float scale = max(1.0 - k, 0.002);
  vec2 d = p - src;
  vec2 q = d / scale;
  float r = length(q);
  float a = atan(q.x, -q.y);
  float cone = haze(q);
  vec2 g = q / cell;
  vec2 c = floor(g), f = fract(g);
  float h = hash(c + seed);
  spark = step(0.86, hash(c + seed + 5.3));
  if (h > density * cone) return 0.0;
  vec2 at = 0.2 + 0.6 * vec2(hash(c + seed + 1.7), hash(c + seed + 9.1));
  vec2 v = (f - at) * cell * scale;
  // The streak: its speed (height units a second) stretches it along its way out.
  float speed = r * rate * k;
  vec2 way = normalize(d + 1e-5);
  float along = dot(v, way);
  vec2 across = v - way * along;
  // Its size and streak kept within its cell, on screen (a cell clips what crosses it).
  float room = 0.3 * cell * scale;
  float len = min(size * (0.5 + hash(c + seed + 3.3)), room);
  along /= min(1.0 + speed * 0.012 / len, room / len);
  // Some bright, most faint: a spark's brightness falls off steeply with its hash.
  float bright = pow(hash(c + seed + 7.7), 3.0) * 1.4 + 0.2;
  // A soft round glow with a bright center.
  float e = length(across + way * along) / len;
  return (exp(-e * e * 2.5) + 0.5 * exp(-e * e * 12.0)) * bright;
}

void main() {
  vec2 px = gl_FragCoord.xy / uPoint;
  vec2 p = gl_FragCoord.xy / uRes.y;
  float aspect = uRes.x / uRes.y;
  float intro = uIntro;
  float t = uTime;
  // The time since the release: the charge comes first.
  float tb = t - CHARGE;

  // The shaft, from a source above the top.
  vec2 src = vec2(0.5 * aspect, 1.16);
  vec2 v = p - src;
  float dist = length(v);
  float ang = atan(v.x, -v.y);
  float spread = 0.3;
  float cone = exp(-ang * ang / (2.0 * spread * spread));
  float rays = 0.55 * noise(vec2(ang * 11.0 + t * 0.05, 0.5)) + 0.45 * noise(vec2(ang * 29.0 - t * 0.08, 3.7));
  rays = rays * rays * (0.75 + 0.5 * noise(vec2(ang * 17.0, dist * 1.8 - t * 0.12)));
  float reach = mix(0.05, 1.5, intro);
  float fall = exp(-dist * 0.7) * smoothstep(reach, reach - 0.6, dist);
  float shaft = cone * (0.22 + 1.5 * rays) * fall * (0.35 + 0.65 * intro);
  float bloom = exp(-dist * dist * 9.0) * intro;

  vec3 c = uDeep * (0.55 + 0.45 * smoothstep(1.0, 0.2, dist));
  c += uBeam * shaft * 0.55;
  c += uCore * (shaft * shaft * 0.35 + bloom * 0.5);

  // The dust, lit mostly in the shaft.
  float light = 0.03 + 1.9 * cone * fall;
  float sp;
  float d = 0.0;
  vec3 dc = vec3(0.0);
  d = dust(px, p, 9.0, 0.10, 1.3, 0.35, 0.5, 11.0, sp) * 0.55; dc += mix(uCore, uSpark, sp * 0.8) * d;
  d = dust(px, p, 17.0, 0.07, 2.1, 0.55, 0.8, 37.0, sp) * 0.8; dc += mix(uCore, uSpark, sp * 0.8) * d;
  d = dust(px, p, 36.0, 0.05, 4.2, 0.9, 1.2, 73.0, sp) * 0.45; dc += mix(uBeam, uCore, 0.5) * d;
  c += dc * light * smoothstep(0.6, 2.4, tb);

  // The charge: only the light at the top edge gathering, softly and ever
  // quicker, as if something behind the header were about to open.
  vec2 bs = vec2(0.5 * aspect, 1.0);
  vec2 db = p - bs;
  float rb = dot(db, db);
  if (tb < 0.0) {
    float u = clamp(t / CHARGE, 0.0, 1.0);
    float e = u * u * u;
    vec2 de = vec2(db.x * 0.45, db.y);
    c += uBeam * exp(-dot(de, de) / (0.004 + 0.01 * e)) * e * 0.9;
    c += uCore * exp(-rb / (0.0015 + 0.003 * e)) * e * 0.6;
  }
  // The release: a flash, and the sparks poured down from the source.
  if (tb >= 0.0 && tb < 5.0) {
    c += uCore * exp(-rb / (0.006 + tb * 0.03)) * exp(-tb * 3.5) * 1.1;
    // The halo, a moment after the release: the light flaring wide, far past
    // the cone across the whole top of the page, and a fan of streaks shot out
    // of the source every way below it, fast and long at first, slowing and
    // fading as they spread.
    float th = tb - 0.08;
    if (th > 0.0) {
      vec2 dw = vec2(db.x * 0.4, db.y * 0.9);
      float flare = smoothstep(0.0, 0.06, th) * exp(-th * 1.5);
      c += uBeam * exp(-dot(dw, dw) / 0.16) * flare * 0.3;
      c += uCore * exp(-dot(dw, dw) / 0.02) * flare * 0.25;
      // The streaks: one ray in a few of \`RAYS\` round the source holds one,
      // its own speed and brightness; its head goes out and slows (to rest at
      // speed / 2.6), its tail as long as it is fast.
      float RAYS = 300.0;
      float ang2 = atan(db.x, -db.y);
      float rr = sqrt(rb);
      float k = 2.6;
      for (int j = 0; j < 2; j++) {
        float off = float(j) * 0.5;
        float bin = floor(ang2 / 6.2831853 * RAYS + off);
        float hb = hash(vec2(bin, 7.0 + float(j)));
        if (hb > 0.22 || abs(ang2) > 1.45) continue;
        float ac = (bin - off + 0.2 + 0.6 * hash(vec2(bin, 3.0 + float(j)))) / RAYS * 6.2831853;
        float v = mix(0.35, 1.2, hash(vec2(bin, 5.0 + float(j))));
        float head = v * (1.0 - exp(-th * k)) / k + 0.03;
        float len = 0.01 + v * exp(-th * k) * 0.05;
        float across = (ang2 - ac) * rr;
        float along = smoothstep(head - len, head, rr) * smoothstep(head + 0.004, head, rr);
        float w = 0.0008 + 0.0006 * hash(vec2(bin, 9.0));
        float streak = along * exp(-across * across / (w * w));
        float bright = 0.4 + 1.2 * pow(hash(vec2(bin, 11.0 + float(j))), 2.0);
        c += mix(uBeam, uCore, 0.4) * streak * bright * exp(-th * 2.8) * exp(-rr * 1.5) * 0.6;
      }
    }
    float life = (0.35 + 0.65 * exp(-tb * 0.8)) * smoothstep(5.0, 2.6, tb);
    vec3 bc = vec3(0.0);
    float b;
    b = burst(p, bs, tb, 0.009, 1.5, 0.55, 0.0012, 5.0, sp); bc += mix(uCore, uSpark, sp) * b;
    b = burst(p, bs, tb, 0.014, 1.15, 0.5, 0.0017, 19.0, sp); bc += mix(uBeam, uCore, 0.5 + 0.5 * sp) * b;
    b = burst(p, bs, tb, 0.021, 0.9, 0.45, 0.0024, 41.0, sp); bc += mix(uBeam, uSpark, sp) * b;
    // Near ones, large and soft, out of focus.
    b = burst(p, bs, tb, 0.06, 0.75, 0.2, 0.009, 67.0, sp) * 0.22; bc += mix(uBeam, uCore, 0.3) * b;
    c += bc * life * 1.3;
    // The glow of the spray itself: its density where it is now, thinning as it spreads.
    float sc = max(1.0 - exp(-tb * 1.1), 0.02);
    c += uBeam * haze(db / sc) / (0.4 + sc * 1.6) * life * 0.6;
  }

  // Soft at the edges: the sides a little darker.
  float side = abs(p.x / aspect - 0.5) * 2.0;
  c *= mix(1.0, 0.7, side * side);
  // Rolled off, not clipped, so the brightest parts keep their color.
  c = vec3(1.0) - exp(-c * 1.15);
  // The grain: still, about 1% either way.
  c += (hash(gl_FragCoord.xy) + hash(gl_FragCoord.xy * 1.3 + 517.0) - 1.0) * 0.012;
  color = vec4(c, 1.0);
}`;

/** How long the shaft takes to reach down and brighten (s). */
const INTRO = 2.2;
/** The charge before the burst (s), as the shader's `CHARGE`. */
const CHARGE = 0.7;
/** How quickly the hand's push comes and goes (s), and its speed eases (s). */
const HAND_FADE = 0.5;
const SPEED_EASE = 0.15;

const toSrgb = (lab: Rgb): Rgb => fromOklab(lab).map((v) => Math.min(1, Math.max(0, linearToSrgb(Math.max(0, v))))) as Rgb;

/** The light in `gl`, drawn with the full-screen triangle the caller binds to attribute 0; null if it does not link. */
export async function makeLight(gl: WebGL2RenderingContext): Promise<(Nebula & { hand(at: [number, number] | null): void }) | null> {
  const [program] = await linkPrograms(gl, [[VERTEX, FRAGMENT]]);
  if (!program) return null;
  const u = Object.fromEntries(
    ['uRes', 'uPoint', 'uTime', 'uIntro', 'uHand', 'uHandOn', 'uHandV', 'uDeep', 'uBeam', 'uCore', 'uSpark'].map((n) => [n, gl.getUniformLocation(program, n)]),
  );
  let colors: Rgb[] = [];
  // The hand: where it is (unit square, y up), how present (0 to 1), its eased speed.
  let at: [number, number] | null = null;
  let last: [number, number] = [0.5, 0.5];
  let on = 0;
  let speed: [number, number] = [0, 0];

  return {
    hand(next) {
      at = next;
      if (next) last = next;
    },
    stroke(dt, path) {
      if (dt <= 0) return on > 0.001;
      on += ((at ? 1 : 0) - on) * (1 - Math.exp(-dt / HAND_FADE));
      const raw: [number, number] = path ? [(path.to[0] - path.from[0]) / dt, (path.to[1] - path.from[1]) / dt] : [0, 0];
      const k = 1 - Math.exp(-dt / SPEED_EASE);
      speed = [speed[0] + (raw[0] - speed[0]) * k, speed[1] + (raw[1] - speed[1]) * k];
      return on > 0.001 || Math.hypot(speed[0], speed[1]) > 1e-3;
    },
    setColors(next) {
      colors = next.map(toSrgb);
    },
    draw({ time, width, height, point }) {
      const intro = Math.min(1, Math.max(0, time - CHARGE) / INTRO);
      const eased = 1 - (1 - intro) ** 3;
      const aspect = width / height;

      gl.bindFramebuffer(gl.FRAMEBUFFER, null);
      gl.viewport(0, 0, width, height);
      gl.useProgram(program);
      gl.uniform2f(u.uRes, width, height);
      gl.uniform1f(u.uPoint, point);
      gl.uniform1f(u.uTime, time);
      gl.uniform1f(u.uIntro, eased);
      gl.uniform2f(u.uHand, last[0] * aspect, last[1]);
      gl.uniform1f(u.uHandOn, on);
      gl.uniform2f(u.uHandV, speed[0] * aspect, speed[1]);
      const [deep, , beam, core, spark] = colors.length === 5 ? colors : ([[0.03, 0.03, 0.04], 0, [0.7, 0.7, 0.75], [0.9, 0.9, 0.92], [0.5, 0.6, 0.9]] as Rgb[]);
      gl.uniform3f(u.uDeep, ...((deep as Rgb).map((v) => v * 0.5) as Rgb));
      gl.uniform3f(u.uBeam, ...(beam as Rgb));
      gl.uniform3f(u.uCore, ...(core as Rgb));
      gl.uniform3f(u.uSpark, ...(spark as Rgb));
      gl.drawArrays(gl.TRIANGLES, 0, 3);
    },
  };
}
