// Les effets de Vega sur la carte graphique. Toutes les coordonnées descendent (0 en haut), comme sur la page ; `F` lit une toile déjà rendue, que WebGL range à l'envers.
const COMMUN = `
#define F(t, p) texture(t, vec2((p).x, 1. - (p).y))
const vec3 CY = vec3(.13, .83, .93), VI = vec3(.55, .32, 1.), RO = vec3(1., .42, .74);
vec3 teinte(float x) { return mix(mix(CY, VI, smoothstep(0., .5, x)), RO, smoothstep(.5, 1., x)); }
float hasard(vec2 p) { p = fract(p * vec2(123.34, 456.21)); p += dot(p, p + 45.32); return fract(p.x * p.y); }
`;
export const SOMMETS = `#version 300 es
out vec2 v; void main() { vec2 p = vec2((gl_VertexID << 1) & 2, gl_VertexID & 2); v = vec2(p.x, 1. - p.y); gl_Position = vec4(p * 2. - 1., 0., 1.); }`;

/** Les deux calques sont côte à côte dans la même image : \`k\` choisit le plein (0) ou ce qui brille (1). */
const COUCHE = `uniform sampler2D L; uniform vec4 boite;
vec4 couche(vec2 uv, float k) { vec2 l = (uv - boite.xy) / boite.zw; if (l.x < .002 || l.x > .998 || l.y < 0. || l.y > 1.) return vec4(0.); return texture(L, vec2((l.x + k) * .5, l.y)); }`;

/** Tout ce qui émet de la lumière : les néons du chat, et la couronne du spectre autour de lui. */
export const LUMIERE = `${COMMUN}${COUCHE}
uniform sampler2D S; uniform vec2 R; uniform vec3 C; uniform vec4 m; in vec2 v; out vec4 o;
void main() {
  float a = couche(v, 0.).a; vec3 c = couche(v, 1.).rgb; vec2 q = (v * R - C.xy) / C.z; float d = length(q), x = 1. - abs(atan(q.x, -q.y)) / 3.14159265;
#if SCENE
  const float n = 72.; float r0 = 142.; float haut = 47.;
#else
  const float n = 40.; float r0 = 134.; float haut = 46.;
#endif
  r0 += m.z * 9. + m.y * 5.; float i = (floor(x * n) + .5) / n, h = texture(S, vec2(i * .96 + .02, .5)).r; h *= h * 1.15; float f = abs(fract(x * n) - .5) * 2., l = r0 + 2.5 + h * haut, px = 1.2 / C.z;
  float barre = smoothstep(.66, .5, f) * smoothstep(r0 - px, r0 + px, d) * smoothstep(l + px, l - px, d);
  float fil = exp(-abs(d - r0 + 5.) * 1.1) * (.16 + m.x * .4);
  c += (teinte(i) * (barre * (.3 + h * .6) + fil * .6) + vec3(barre * h * h * .12)) * (1. - a) * smoothstep(0., .25, m.x);
  o = vec4(c, 1.);
}`;

/** Échos : l'image d'avant, un peu plus grande et un peu plus pâle, derrière la nouvelle. */
export const ECHO = `${COMMUN}
uniform sampler2D E, P; uniform vec2 c, R; uniform vec3 m; in vec2 v; out vec4 o;
void main() { vec2 q = (v - c) * R; float a = .006 * sin(m.z * .7) * m.x; q = mat2(cos(a), -sin(a), sin(a), cos(a)) * q; vec2 u = c + q / R * (1. - .010 - m.x * .012 - m.y * .035); vec3 p = F(P, u).rgb; p = mix(p, p.brg, .035); o = vec4(max(p * (.80 + m.x * .13) - .008, F(E, v).rgb * (.2 + m.x * .5)), 1.); }`;

export const FLOU = `${COMMUN}
uniform sampler2D E; uniform vec2 d; in vec2 v; out vec4 o;
void main() { o = vec4(F(E, v).rgb * .227 + (F(E, v + d * 1.385).rgb + F(E, v - d * 1.385).rgb) * .316 + (F(E, v + d * 3.231).rgb + F(E, v - d * 3.231).rgb) * .0703, 1.); }`;

export const POINTS_V = `#version 300 es
layout(location = 0) in vec4 p; layout(location = 1) in vec4 c; uniform vec2 R; out vec4 k; out float r;
void main() { k = c; r = p.w; gl_Position = vec4(p.x / R.x * 2. - 1., 1. - p.y / R.y * 2., 0., 1.); gl_PointSize = p.z; }`;
/** Une étoile à quatre branches, avec un centre blanc. Au-delà de 500, `r` demande un cœur. */
export const POINTS_F = `in vec4 k; in float r; out vec4 o;
void main() { vec2 p = gl_PointCoord * 2. - 1.; float d = length(p); if (r > 500.) { float t = r - 1000.; vec2 q = mat2(cos(t), -sin(t), sin(t), cos(t)) * p * vec2(1.5, -1.5) + vec2(0., .12); float a = dot(q, q) - 1., f = a * a * a - q.x * q.x * q.y * q.y * q.y, b = smoothstep(.10, -.10, f); o = vec4(k.rgb * (b * .95 + exp(-d * d * 4.) * .3 * smoothstep(1., .7, d)) + vec3(.35) * b * smoothstep(.5, 0., length(p - vec2(-.25, -.28))) * k.a, 1.); return; } p = abs(mat2(cos(r), -sin(r), sin(r), cos(r)) * p); float e = max(0., 1. - pow(p.x + .0001, .5) - pow(p.y + .0001, .5)), g = exp(-d * d * 9.) * .7; float s = smoothstep(0., .16, e) + g * smoothstep(1., .6, d); o = vec4(k.rgb * s + vec3(e * e * 1.6) * k.a, 1.); }`;

export const COMPOSE = `${COMMUN}${COUCHE}
uniform sampler2D S, E, B1, B2, B3, P; uniform vec2 R; uniform vec3 C; uniform vec4 m, n; uniform vec2 ondes[4]; in vec2 v; out vec4 o;
float bruit(vec2 p) { vec2 i = floor(p), f = fract(p); f = f * f * (3. - 2. * f); return mix(mix(hasard(i), hasard(i + vec2(1, 0)), f.x), mix(hasard(i + vec2(0, 1)), hasard(i + vec2(1, 1)), f.x), f.y); }
float nuage(vec2 p) { float a = .5, s = 0.; for (int i = 0; i < 4; i++) { s += a * bruit(p); p = mat2(1.6, 1.2, -1.2, 1.6) * p + 7.3; a *= .5; } return s; }
void main() {
  vec2 uv = v; float choc = 0., reflet = 0., prof = 0.;
#if SCENE
  // le sol mouillé : ce qui est au-dessus s'y reflète, brouillé par les vaguelettes
  const float SOL = .835; if (uv.y > SOL) { prof = (uv.y - SOL) / (1. - SOL); reflet = 1.; float x = uv.x * R.x / R.y; uv.x += (sin(uv.y * 190. - m.w * 3.1 + x * 7.) * .0022 + sin(uv.y * 71. + m.w * 2.3 - x * 13.) * .003) * (.35 + prof + m.y * .8); uv.y = SOL - (uv.y - SOL) * 1.55; }
#endif
  // les ondes de choc tordent l'image
  for (int i = 0; i < 4; i++) { vec2 q = (uv * R - C.xy) / C.z; float d = length(q) + .001, l = 9. + ondes[i].x * .07, e = exp(-pow((d - ondes[i].x) / l, 2.)) * ondes[i].y; uv -= q / d * e * 9. * C.z / R; choc += e; }
  // coupures d'image
  if (n.x > .01) { float t = floor(m.w * 24.), y = floor(uv.y * 26.); float s = step(1. - n.x * .55, hasard(vec2(y, t))); uv.x += (hasard(vec2(t, y * 3.1)) - .5) * s * n.x * .16; }
  vec2 q = (uv * R - C.xy) / C.z; float d = length(q);
#if NIVEAU > 1
  vec2 z = q * .0085; float f = nuage(z + vec2(m.w * .03, m.w * .05)), g = nuage(z * 1.5 + f * 1.9 + vec2(-m.w * .06, m.w * .11 + m.y * .25));
  vec3 c = mix(vec3(.018, .014, .04), vec3(.17, .07, .44), smoothstep(.28, .82, g)); c = mix(c, vec3(.02, .3, .42), smoothstep(.48, .95, f) * .7); c += vec3(.62, .1, .4) * pow(g, 4.) * (.25 + m.y * 2.4);
#else
  float g = .5; vec3 c = mix(vec3(.02, .016, .05), vec3(.12, .06, .3), exp(-d * .008));
#endif
  c *= .3 + m.x * .85 + m.z * .35; c *= mix(1., smoothstep(420., 40., d), .75);
#if SCENE
  // projecteurs qui balaient sur le tempo
  for (int i = 0; i < 4; i++) { float k = float(i), a = (k - 1.5) * .34 + sin(n.w * .7854 + k * 1.7) * .3; vec2 b = vec2(C.x / C.z * (k - 1.5) * .55, -C.y / C.z - 30.), w = q - b; float s = w.x * cos(a) - w.y * sin(a), l = w.x * sin(a) + w.y * cos(a); c += teinte(k / 3.) * exp(-pow(s / (5. + l * .085), 2.)) * smoothstep(620., 0., l) * step(0., l) * (.06 + m.x * .32) * (.45 + g); }
#endif
  float k = (.2 + n.x * 9. + choc * 2.6 + m.z * 1.2 + n.z * .7) * C.z * .55 / R.x; vec4 a = couche(uv, 0.);
#if NIVEAU > 1
  c += F(P, uv).rgb * .62 * (1. - a.a);
  // rayons qui partent du chat
  vec3 y = vec3(0.); vec2 ce = C.xy / R, pas = (ce - uv) / 14.; float w = 1.; for (int i = 0; i < 12; i++) { y += F(B2, uv + pas * (float(i) + hasard(v * R) * .9)).rgb * w; w *= .88; } c += y * (.022 + m.x * .06 + m.z * .05) * (1. - a.a * .82);
#endif
  if (k * R.x > .5) { vec4 r = couche(uv + vec2(k, 0.), 0.), b = couche(uv - vec2(k, 0.), 0.); c = vec3(c.r * (1. - r.a) + r.r, c.g * (1. - a.a) + a.g, c.b * (1. - b.a) + b.b); } else c = c * (1. - a.a) + a.rgb;
  vec3 e = vec3(F(E, uv + vec2(k, 0.)).r, F(E, uv).g, F(E, uv - vec2(k, 0.)).b), h = F(B1, uv).rgb * .5 + F(B2, uv).rgb * .62 + F(B3, uv).rgb * .85;
  c += e + h * (.42 + m.x * .3 + m.z * .4); c += teinte(fract(d * .002 + .3)) * choc * .3;
  c = mix(c, vec3(dot(c, vec3(.3, .55, .15))) * vec3(.62, .66, .8), n.y * .8);
#if SCENE
  if (reflet > 0.) c = c * .62 * pow(1. - prof, 1.5) + vec3(.012, .009, .026); else c += VI * exp(-abs(uv.y - SOL) * 160.) * (.05 + m.x * .12);
#endif
  // trop de lumière : la couleur reste, seul le cœur blanchit
  float x = max(c.r, max(c.g, c.b)); if (x > 1.) c = mix(c / x, vec3(1.), smoothstep(1., 4., x) * .75);
  vec2 vi = v - .5; c *= 1. - dot(vi, vi) * .7; c += (hasard(v * R + fract(m.w) * 61.) - .5) * .026; o = vec4(c, 1.);
}`;
