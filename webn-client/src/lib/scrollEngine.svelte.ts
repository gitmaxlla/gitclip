export interface ScrollAnimatorOptions {
  scrollOffsetExternalScale?: number;

  scrollImpulseThreshold?: number;
  scrollImpulseTimerMs?: number;

  scrollPeekThreshold?: number;

  getItemsTotal: () => number;
};

const defaults = {
  scrollOffsetExternalScale: 1.0,
  scrollImpulseThreshold: 7.0,
  scrollImpulseTimerMs: 200.0,
  scrollPeekThreshold: 60.0,
  getItemsTotal: () => 0
} satisfies ScrollAnimatorOptions;

export class ScrollAnimator {
  #scrollingY = false;
  #scrollingX = false;
  #snapping = false;

  #prevScrollX = 0;
  #prevScrollY = 0;

  #scrollOffsetY = 0;
  #scrollOffsetX = 0;
  #scrollPeekThreshold: number;

  #scrollOffsetYOutput = $state(0);
  #scrollOffsetXOutput = $state(0);

  #curr = $state(1);
  #getItemsTotal: () => number;

  #scrollOffsetExternalScale: number;

  #scrollImpulseThreshold: number;
  #scrollImpulse = 0;

  #overrideScrollDir = false;
  #overridenScrollDir = 1;

  #scrollImpulseTimerMs: number;
  #scrollTimer = 0;
  #scrollTimerFired = false;

  #prevStepTime: DOMHighResTimeStamp = undefined;

  constructor(options: ScrollAnimatorOptions = {}) {
    const {
      scrollOffsetExternalScale = defaults.scrollOffsetExternalScale,
      scrollImpulseThreshold = defaults.scrollImpulseThreshold,
      scrollImpulseTimerMs = defaults.scrollImpulseTimerMs,
      scrollPeekThreshold = defaults.scrollPeekThreshold,
      getItemsTotal = defaults.getItemsTotal
    } = options;

    this.#scrollOffsetExternalScale = scrollOffsetExternalScale;
    this.#scrollImpulseThreshold = scrollImpulseThreshold;
    this.#scrollImpulseTimerMs = scrollImpulseTimerMs;
    this.#scrollPeekThreshold = scrollPeekThreshold;
    this.#getItemsTotal = getItemsTotal;
  }

  start() {
    requestAnimationFrame(this.#step);
  }

  get offsetY(): number {
    return this.#scrollOffsetYOutput;
  }

  get offsetX(): number {
    return this.#scrollOffsetXOutput;
  }

  get curr(): number {
    return this.#curr;
  }

  #getDelta = (current: DOMHighResTimeStamp) => {
    let dT = 0;

    if (this.#prevStepTime !== undefined) {
      dT = current - this.#prevStepTime;
    }

    return dT;
  }

  #updateScrollTimer = (dT: DOMHighResTimeStamp) => {
    if (!this.#scrollTimerFired) {
      this.#scrollTimer -= dT;

      if (this.#scrollTimer < 0) {
        this.#scrollTimerFired = true;
      }
    }
  }

  #proceedUnscroll = (dT: DOMHighResTimeStamp) => {
    this.#scrollOffsetY += dT * -this.#scrollOffsetY * ((101 - this.#offsetYAbs) / 10000);
  }

  #proceedSnap = (dT: DOMHighResTimeStamp) => {
    this.#scrollOffsetY += dT * this.#offsetDir * ((101 - this.#offsetYAbs) / 100);
  }

  #resetScroll = () => {
    this.#scrollOffsetY = 0;
    this.#scrollingY = false;
    this.#snapping = false;
    this.#overrideScrollDir = false;
  }

  // Animation is uneven because I need to use Euler something something
  #step = (currentStepTime: DOMHighResTimeStamp) => {
    let dT = this.#getDelta(currentStepTime);
    this.#updateScrollTimer(dT);

    if (!this.#scrollingY) {
      if (this.#snapping) {
        this.#proceedSnap(dT);
      } else {
        this.#proceedUnscroll(dT);
      }
    }

    if (!this.#scrollingX) {
      this.#scrollOffsetX += dT * -this.#scrollOffsetX * ((301 - this.#offsetXAbs) / 30000);
    }

    if (Math.abs(this.#scrollOffsetY) > 100) {
      if (this.#scrollOffsetY > 0 && this.#curr < this.#total) {
        this.#curr += 1;
      } else if (this.#curr > 0) {
        this.#curr -= 1;
      }

      this.#resetScroll();
    }

    this.#scrollOffsetXOutput = this.#scrollOffsetX;
    this.#scrollOffsetYOutput = this.#scrollOffsetY;
    this.#prevStepTime = currentStepTime;

    requestAnimationFrame(this.#step);
  };

  get #offsetDir(): number {
    if (this.#overrideScrollDir) return this.#overridenScrollDir
    if (this.#scrollOffsetY == 0) return 0;
    return this.#scrollOffsetY / Math.abs(this.#scrollOffsetY);
  }

  get #offsetYAbs(): number {
    return Math.abs(this.#scrollOffsetYOutput);
  }

  get #offsetXAbs(): number {
    return Math.abs(this.#scrollOffsetXOutput);
  }

  get #total(): number {
    return this.#getItemsTotal();
  }

  #resetScrollTimer = () => {
    this.#resetScrollImpulse();
    this.#scrollTimerFired = false;
    this.#scrollTimer = this.#scrollImpulseTimerMs;
  }

  #resetScrollImpulse = () => {
    this.#scrollImpulse = 0;
  }

  onScrollStart = (e: PointerEvent) => {
    this.#resetScrollTimer();
    this.#prevScrollY = e.clientY;
    this.#prevScrollX = e.clientX;
    this.#scrollingY = true;
    this.#scrollingX = true;
  };

  onScrollEnd = (e: PointerEvent) => {
    this.#scrollingY = false;
    this.#scrollingX = false;
    if (!this.#scrollTimerFired && (this.#scrollImpulse > this.#scrollImpulseThreshold)) {
      this.#snapping = true;
    }

    if (this.#offsetYAbs > this.#scrollPeekThreshold) {
      this.#snapping = true;
    }
  };

  onScroll = (e: PointerEvent) => {
    if (this.#scrollingY) {
      const offsetY = 100 * ((this.#prevScrollY - e.clientY) / window.innerHeight);
      const offsetX = 100 * ((this.#prevScrollX - e.clientX) / window.innerWidth);
      this.#scrollImpulse += Math.abs(offsetY);
      this.#scrollOffsetY += offsetY * this.#scrollOffsetExternalScale;

      if (
        (this.#curr == 0 && this.#scrollOffsetY < 0 && offsetY < 0) ||
        (this.#curr == this.#total - 1 && this.#scrollOffsetY > 0 && offsetY > 0)
      ) {
        this.#scrollOffsetY = 0;
      }

      this.#scrollOffsetX = offsetX * 2.0;
      if (this.#scrollOffsetX > 60.0) {
        this.#scrollOffsetX *= (1 + (offsetX - 30) / 8);
      }

      if(this.#scrollOffsetX < 0) {
        this.#scrollOffsetX = 0;
      }

      this.#prevScrollY = e.clientY;
    }
  };

  triggerNext = () => {
    this.#overrideScrollDir = true;
    this.#overridenScrollDir = 1;
    this.#snapping = true;
  }

  triggerPrev = () => {
    this.#overrideScrollDir = true;
    this.#overridenScrollDir = -1;
    this.#snapping = true;
  }
}
