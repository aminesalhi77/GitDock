// Startup intro sounds. Synthesised with the Web Audio API (no audio files) and scheduled
// on the same timeline as the picture (introTimeline.ts), so each sound lands on its
// movement. Every time below is in milliseconds from the start of the intro.
import { INTRO_MS, LAYER_KEYS } from "./introTimeline";

const MASTER_GAIN = 0.8;
// Bell and whoosh tails ring a little past the 9 s picture before the context closes.
const TAIL_MS = 2500;

type Out = AudioNode;
export type IntroCue = { at: number; play: (ctx: BaseAudioContext, out: Out, t: number) => void };

const noiseCache = new WeakMap<BaseAudioContext, AudioBuffer>();

function noiseBuffer(ctx: BaseAudioContext): AudioBuffer {
  let buf = noiseCache.get(ctx);
  if (!buf) {
    buf = ctx.createBuffer(1, Math.floor(ctx.sampleRate * 1.5), ctx.sampleRate);
    const data = buf.getChannelData(0);
    for (let i = 0; i < data.length; i++) data[i] = Math.random() * 2 - 1;
    noiseCache.set(ctx, buf);
  }
  return buf;
}

// Fast attack, exponential decay to silence. Exponential ramps cannot reach 0, so use 0.0001.
function envelope(g: GainNode, t: number, peak: number, attack: number, release: number) {
  g.gain.setValueAtTime(0.0001, t);
  g.gain.exponentialRampToValueAtTime(peak, t + attack);
  g.gain.exponentialRampToValueAtTime(0.0001, t + attack + release);
}

/** Air or water sweep: band-passed noise that rises or falls in pitch. */
function whoosh(ctx: BaseAudioContext, out: Out, t: number, dur: number, f0: number, f1: number, peak: number) {
  const src = ctx.createBufferSource();
  src.buffer = noiseBuffer(ctx);
  src.loop = true;
  const band = ctx.createBiquadFilter();
  band.type = "bandpass";
  band.Q.value = 0.9;
  band.frequency.setValueAtTime(f0, t);
  band.frequency.exponentialRampToValueAtTime(f1, t + dur);
  const g = ctx.createGain();
  g.gain.setValueAtTime(0.0001, t);
  g.gain.exponentialRampToValueAtTime(peak, t + dur * 0.35);
  g.gain.exponentialRampToValueAtTime(0.0001, t + dur);
  src.connect(band).connect(g).connect(out);
  src.start(t);
  src.stop(t + dur + 0.05);
}

/** Low knock with a quick pitch drop: footsteps, landings, the heavy container. */
function thump(ctx: BaseAudioContext, out: Out, t: number, f: number, peak: number) {
  const o = ctx.createOscillator();
  o.type = "sine";
  o.frequency.setValueAtTime(f * 2, t);
  o.frequency.exponentialRampToValueAtTime(f, t + 0.07);
  const g = ctx.createGain();
  envelope(g, t, peak, 0.004, 0.22);
  o.connect(g).connect(out);
  o.start(t);
  o.stop(t + 0.3);
}

/** Very short high-passed noise click: conveyor rollers, small impacts. */
function tick(ctx: BaseAudioContext, out: Out, t: number, peak: number) {
  const src = ctx.createBufferSource();
  src.buffer = noiseBuffer(ctx);
  const hp = ctx.createBiquadFilter();
  hp.type = "highpass";
  hp.frequency.value = 2200;
  const g = ctx.createGain();
  envelope(g, t, peak, 0.001, 0.02);
  src.connect(hp).connect(g).connect(out);
  src.start(t, Math.random() * 1.0, 0.04);
}

/** Short pitch-gliding blip: cat hops, bubbles, a falling whistle. */
function blip(ctx: BaseAudioContext, out: Out, t: number, f0: number, f1: number, dur: number, peak: number) {
  const o = ctx.createOscillator();
  o.type = "sine";
  o.frequency.setValueAtTime(f0, t);
  o.frequency.exponentialRampToValueAtTime(f1, t + dur);
  const g = ctx.createGain();
  envelope(g, t, peak, 0.006, dur);
  o.connect(g).connect(out);
  o.start(t);
  o.stop(t + dur + 0.05);
}

/** Soft bell: a sine with two quiet overtones. Used for the final chime. */
function bell(ctx: BaseAudioContext, out: Out, t: number, f: number, peak: number) {
  const partials: Array<[number, number]> = [
    [1, 1],
    [2.0, 0.35],
    [3.01, 0.12],
  ];
  for (const [ratio, level] of partials) {
    const o = ctx.createOscillator();
    o.type = "sine";
    o.frequency.value = f * ratio;
    const g = ctx.createGain();
    envelope(g, t, peak * level, 0.01, 1.8 / ratio);
    o.connect(g).connect(out);
    o.start(t);
    o.stop(t + 2.0);
  }
}

/** Motor hum for the crane. Fades in and out so it does not click. */
function hum(ctx: BaseAudioContext, out: Out, t: number, dur: number, f: number, peak: number) {
  const o = ctx.createOscillator();
  o.type = "sawtooth";
  o.frequency.value = f;
  const lp = ctx.createBiquadFilter();
  lp.type = "lowpass";
  lp.frequency.value = 160;
  const g = ctx.createGain();
  g.gain.setValueAtTime(0.0001, t);
  g.gain.exponentialRampToValueAtTime(peak, t + 0.4);
  g.gain.setValueAtTime(peak, t + dur - 0.5);
  g.gain.exponentialRampToValueAtTime(0.0001, t + dur);
  o.connect(lp).connect(g).connect(out);
  o.start(t);
  o.stop(t + dur + 0.05);
}

/** Slow creak for a container swaying on its cable. */
function creak(ctx: BaseAudioContext, out: Out, t: number, dur: number, f: number, peak: number) {
  const o = ctx.createOscillator();
  o.type = "triangle";
  o.frequency.setValueAtTime(f, t);
  o.frequency.linearRampToValueAtTime(f * 0.92, t + dur);
  const g = ctx.createGain();
  g.gain.setValueAtTime(0.0001, t);
  g.gain.exponentialRampToValueAtTime(peak, t + dur * 0.3);
  g.gain.exponentialRampToValueAtTime(0.0001, t + dur);
  o.connect(g).connect(out);
  o.start(t);
  o.stop(t + dur + 0.05);
}

/** Metal clank: a struck tone with an inharmonic partial. */
function clank(ctx: BaseAudioContext, out: Out, t: number, peak: number) {
  for (const [ratio, level] of [[1, 1], [2.71, 0.4]] as const) {
    const o = ctx.createOscillator();
    o.type = "sine";
    o.frequency.value = 320 * ratio;
    const g = ctx.createGain();
    envelope(g, t, peak * level, 0.002, 0.3);
    o.connect(g).connect(out);
    o.start(t);
    o.stop(t + 0.4);
  }
}

/** Every sound in the intro, keyed to the movement it accompanies. */
export function introCues(): IntroCue[] {
  const cues: IntroCue[] = [];
  const add = (at: number, play: IntroCue["play"]) => cues.push({ at, play });

  // The dock slides in from the left.
  add(0, (c, o, t) => whoosh(c, o, t, 1.0, 300, 1200, 0.16));

  // The cat walks in: one footstep per step, alternating pitch.
  const steps = LAYER_KEYS.cat.map((k) => k[0]).filter((ms) => ms >= 400 && ms <= 2150);
  steps.forEach((ms, i) => add(ms, (c, o, t) => {
    thump(c, o, t, i % 2 ? 118 : 138, 0.16);
    tick(c, o, t, 0.04);
  }));

  // The box rides the conveyor to the cat's hand.
  for (let ms = 1100; ms <= 2150; ms += 125) add(ms, (c, o, t) => tick(c, o, t, 0.05));

  // The crane lowers the container: motor hum while it moves.
  add(1000, (c, o, t) => hum(c, o, t, 1.6, 55, 0.07));

  // The container lands; the ship swims in from the right with water.
  add(2600, (c, o, t) => clank(c, o, t, 0.2));
  add(2600, (c, o, t) => whoosh(c, o, t, 1.2, 350, 900, 0.13));

  // The cat hops twice on the ship's deck.
  add(3650, (c, o, t) => blip(c, o, t, 420, 620, 0.12, 0.12));
  add(3800, (c, o, t) => thump(c, o, t, 90, 0.14));
  add(3950, (c, o, t) => blip(c, o, t, 470, 700, 0.12, 0.12));
  add(4100, (c, o, t) => thump(c, o, t, 90, 0.14));

  // The ship bobs in the water: a bubble at each bob.
  for (const ms of LAYER_KEYS.ship.map((k) => k[0]).filter((m) => m >= 4600 && m <= 6200)) {
    add(ms, (c, o, t) => {
      blip(c, o, t, 520, 980, 0.09, 0.07);
      blip(c, o, t + 0.06, 700, 1200, 0.06, 0.04);
    });
  }

  // The hanging container sways on its cable.
  add(5000, (c, o, t) => creak(c, o, t, 1.05, 150, 0.03));

  // The top container drops onto the stack, then lands with a heavy knock.
  add(5300, (c, o, t) => blip(c, o, t, 1500, 500, 0.25, 0.09));
  add(6300, (c, o, t) => {
    thump(c, o, t, 70, 0.34);
    clank(c, o, t, 0.18);
    tick(c, o, t, 0.12);
  });

  // The mark shrinks into the sidebar: a rising chord that resolves on C.
  add(8200, (c, o, t) => bell(c, o, t, 523.25, 0.12));
  add(8420, (c, o, t) => bell(c, o, t, 659.25, 0.1));
  add(8640, (c, o, t) => bell(c, o, t, 783.99, 0.1));
  add(8900, (c, o, t) => bell(c, o, t, 1046.5, 0.16));

  return cues;
}

/**
 * Schedule the intro on `out`. `startAt` is the AudioContext time of picture time zero, and
 * `elapsedMs` is how far into the picture we already are. Cues that have already passed are
 * skipped, so a late start (after a click that unlocks audio) stays in sync with the picture.
 */
export function scheduleIntroSound(ctx: BaseAudioContext, out: Out, startAt: number, elapsedMs = 0) {
  for (const cue of introCues()) {
    if (cue.at < elapsedMs) continue;
    cue.play(ctx, out, startAt + (cue.at - elapsedMs) / 1000);
  }
}

export type IntroSoundHandle = { stop: () => void };

/**
 * Start the intro sound with the picture. Returns null if Web Audio is unavailable.
 * Webviews may block audio until the user interacts. The context then stays suspended, and
 * the first click or key press resumes it. Cues that have already passed are skipped.
 */
export function startIntroSound(): IntroSoundHandle | null {
  const Ctor: typeof AudioContext | undefined =
    typeof window !== "undefined" ? window.AudioContext || (window as { webkitAudioContext?: typeof AudioContext }).webkitAudioContext : undefined;
  if (!Ctor) return null;
  let ctx: AudioContext;
  try {
    ctx = new Ctor();
  } catch {
    return null;
  }
  const began = performance.now();
  let scheduled = false;
  let closed = false;

  const schedule = () => {
    if (scheduled || closed) return;
    scheduled = true;
    unlisten();
    const master = ctx.createGain();
    master.gain.value = MASTER_GAIN;
    const limiter = ctx.createDynamicsCompressor();
    master.connect(limiter).connect(ctx.destination);
    const elapsed = performance.now() - began;
    if (elapsed >= INTRO_MS) return;
    scheduleIntroSound(ctx, master, ctx.currentTime + 0.05, elapsed);
  };

  const resume = () => {
    if (scheduled || closed) return;
    void ctx.resume().then(() => {
      if (ctx.state === "running") schedule();
    }, () => {});
  };

  const UNLOCK_EVENTS = ["pointerdown", "keydown", "touchend"] as const;
  const unlisten = () => {
    for (const ev of UNLOCK_EVENTS) window.removeEventListener(ev, resume, true);
  };

  if (ctx.state === "running") {
    schedule();
  } else {
    for (const ev of UNLOCK_EVENTS) window.addEventListener(ev, resume, true);
    resume();
  }

  return {
    stop() {
      // Stopped early (replay, unmount, or StrictMode's double effect): silence now.
      // Stopped at the end: let the final bell ring out before closing.
      unlisten();
      closed = true;
      const elapsed = performance.now() - began;
      const delay = elapsed < INTRO_MS - 100 ? 0 : TAIL_MS;
      window.setTimeout(() => void ctx.close().catch(() => {}), delay);
    },
  };
}
