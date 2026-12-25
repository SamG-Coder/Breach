// Dresses people while the game runs. In front of both mirrors a body has to be made anew with every change,
// which takes a third of a second. A worker does that; the old body stays until the new one is there.

export class Looks {
  /**
   * What `boot` gives back: `module` is the compiled game, `core` the same thing in this thread, for browsers
   * without workers, and `rough` how much larger triangles may be on a small screen.
   */
  constructor(app, { module, core, rough = 1 }) {
    Object.assign(this, { app, module, core, rough });
    /** What is wanted for each of the two bodies, and what is on its way. */
    this.want = new Map();
    this.busy = false;
    this.n = 0;
    app.on('looks', (e) => this.dress(e.slot === 'you' ? 0 : 1, e.code));
  }
  /** Only the latest look of a body counts. Whatever was asked for before it is forgotten. */
  dress(slot, code) {
    this.want.set(slot, { code, n: ++this.n });
    this.next();
  }
  next() {
    if (this.busy) return;
    const [slot, job] = this.want.entries().next().value ?? [];
    if (!job) return;
    this.want.delete(slot);
    this.busy = true;
    const done = (bytes) => {
      this.busy = false;
      // Another one has been asked for meanwhile: this body is out of fashion already.
      if (bytes && !this.want.has(slot)) this.app.game?.reshape?.(slot, bytes);
      this.next();
    };
    this.bake(slot, job.code).then(done, (e) => {
      console.error('Nobody could make that body:', e);
      done(null);
    });
  }
  async bake(slot, code) {
    if (this.alone) return this.here(slot, code);
    try {
      return await this.send(slot, code);
    } catch (e) {
      console.warn('No worker, so bodies are made right here:', e);
      this.alone = true;
      return this.here(slot, code);
    }
  }
  here(slot, code) {
    return new Promise((ok) => setTimeout(() => ok(this.core.bake_looks(slot, code, this.rough))));
  }
  send(slot, code) {
    return new Promise((ok, no) => {
      if (!this.worker) {
        this.worker = new Worker(new URL('./worker.js', import.meta.url), { type: 'module' });
        this.worker.postMessage({ module: this.module });
      }
      const w = this.worker;
      const late = setTimeout(() => no(new Error('the worker does not answer')), 9000);
      w.onerror = (e) => no(new Error(e.message || 'the worker did not start'));
      w.onmessage = ({ data }) => {
        if (data.ready) return;
        clearTimeout(late);
        data.bytes ? ok(data.bytes) : no(new Error(data.error));
      };
      w.postMessage({ looks: { slot, code }, rough: this.rough });
    });
  }
}
