export class RingAverager {
  #buffer: number[];
  #pos: number = 0;
  #len;

  constructor(sampling: number) {
    this.#len = sampling;
    this.#buffer = Array(this.#len).fill(0);
  }

  pushRetrive(val: number): number {
    this.#buffer[++this.#pos % this.#len] = val;
    return this.#buffer.reduce((acc, val) => acc + val, 0);
  }
}
