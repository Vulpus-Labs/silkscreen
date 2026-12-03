// The engine's share of the audio thread: time spent rendering over the
// time the quanta stand for, reported over a window of quanta.
//
// An AudioWorklet may have no fine clock (Chrome's has Date.now() alone,
// in whole milliseconds). A quantum renders in a fraction of one, but
// quanta start at phases unrelated to the clock's ticks, so the sum of
// whole-millisecond differences over a window averages to the true sum.
// In practice it doesn't at light loads: quanta come in bursts on the
// device's callback, not at random phases, and a load of a fraction of a
// percent reads as anything up to a few percent. So a coarse clock's
// readings below COARSE_FLOOR are reported as "below it" (design/hosts.md).
// Nothing here allocates.

/** Below this load a whole-millisecond clock can't be believed. */
export const COARSE_FLOOR = 0.05;

export class LoadMeter {
  /**
   * @param {number} quantumMs  the audio time one quantum stands for
   * @param {number} window     quanta per report
   * @param {() => number} now  a clock in milliseconds
   */
  constructor(quantumMs, window, now) {
    this.quantumMs = quantumMs;
    this.window = window;
    this.now = now;
    this.busy = 0;
    this.count = 0;
  }

  /** Before rendering: the clock's reading, to hand to `end`. */
  begin() {
    return this.now();
  }

  /**
   * After rendering. Returns the window's load (0 = idle, 1 = all of the
   * budget) when a window completes, or -1.
   */
  end(start) {
    this.busy += this.now() - start;
    if (++this.count < this.window) return -1;
    const load = this.busy / (this.count * this.quantumMs);
    this.busy = 0;
    this.count = 0;
    return load;
  }
}

/**
 * The finest clock in scope, and the load below which its readings can't
 * be believed: 0 for performance.now(), COARSE_FLOOR for Date.now().
 *
 * @returns {{ now: () => number, floor: number }}
 */
export function clock() {
  return typeof performance !== "undefined" && performance.now
    ? { now: () => performance.now(), floor: 0 }
    : { now: () => Date.now(), floor: COARSE_FLOOR };
}
