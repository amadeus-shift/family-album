// Leporello: the five cards are one unfolded leporello. Each card is a page, the folds lie between them, and the strip
// from the logo runs across all of them. Worked out on the whole strip, so that the edges meet.
import type {Theme} from 'screenshot-studio';

const FOLDED = /* glsl */ `
float below(float d, float at) { return smoothstep(-.8, .8, (d - at) * u_size.y); }
vec4 shade(vec2 p) {
  float x = p.x / u_size.x, y = p.y / u_size.y;
  float page = floor(x), in_page = fract(x), odd = mod(page, 2.);
  // Down on one page, up on the next.
  float d = y - (.45 + .13 * abs(mod(x, 2.) - 1.));
  vec3 paper = mix(u_paper1, u_background, smoothstep(0., .5, y));
  vec3 strip = mix(u_strip1, u_strip2, p.x / u_strip.x);
  vec3 ground = mix(u_ground1, u_ground2, smoothstep(.55, 1., y));
  vec3 c = mix(paper, strip, below(d, 0.));
  c = mix(c, ground, below(d, .16));
  // Light falls on every other page; the others lie in a teal shadow, deepest in the fold.
  float shadow = odd * (.55 + .25 * in_page + .6 * exp(-in_page * 14.));
  return vec4(c * mix(vec3(1.), vec3(.80, .93, .925), shadow), 1.);
}`;

export default {
  shader: {source: FOLDED, uniforms: {u_paper1: 'var(--paper)', u_strip1: 'var(--strip-1)', u_strip2: 'var(--strip-2)', u_ground1: 'var(--ground-1)', u_ground2: 'var(--ground-2)'}},
} satisfies Theme;
