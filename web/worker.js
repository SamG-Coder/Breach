// Makes land, leaves and people away from the main thread: all of them once while loading, and later
// whoever changes their looks.
import init, * as core from './breach.js';

let ready = null;
onmessage = async ({ data }) => {
  if (data.module) {
    ready = init({ module_or_path: data.module });
    await ready;
    return postMessage({ ready: true });
  }
  await ready;
  try {
    const bytes = data.looks ? core.bake_looks(data.looks.slot, data.looks.code, data.rough) : core.bake(data.i, data.rough);
    postMessage({ i: data.i, bytes }, [bytes.buffer]);
  } catch (e) {
    postMessage({ i: data.i, error: String(e) });
  }
};
