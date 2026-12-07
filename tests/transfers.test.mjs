import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import test from 'node:test';
import vm from 'node:vm';

const source = await readFile(new URL('../assets/bridge.js', import.meta.url), 'utf8');
const tick = () => new Promise(resolve => setImmediate(resolve));
const deferred = () => {
  let resolve;
  const promise = new Promise(done => { resolve = done; });
  return { promise, resolve };
};
async function until(predicate) {
  for (let i = 0; i < 100; i++) { if (predicate()) return; await tick(); }
  assert.fail('Timed out waiting for transfer');
}
const response = (data, status = 200) => new Response(status === 204 ? null : JSON.stringify(data), { status });

// Small DOM surface for exercising the real queue and its rendered controls.
function element() {
  return {
    children: [], listeners: {}, dataset: {}, classList: { toggle() {} },
    append(...children) { this.children.push(...children); },
    replaceChildren() { this.children = []; },
    setAttribute() {}, click() {}, showModal() {}, remove() { this.removed = true; },
    addEventListener(type, handler) { this.listeners[type] = handler; },
  };
}
function harness(fetch, { confirm = true, restoring = false } = {}) {
  const ids = new Map(['transfer-panel', 'transfer-list', 'purge-transfers', 'minimize-transfers', 'connection-label'].map(id => [id, element()]));
  const document = { body: element(), documentElement: element(), listeners: {}, created: [],
    getElementById: id => ids.get(id),
    createElement() { const node = element(); this.created.push(node); return node; },
    addEventListener(type, handler) { this.listeners[type] = handler; },
  };
  const calls = [];
  const context = vm.createContext({ document, crypto, performance, AbortController,
    CustomEvent: class {}, EventSource: class { addEventListener() {} }, setInterval() {},
    window: { confirm: () => confirm, dispatchEvent() {}, addEventListener() {} },
    fetch: (url, options) => { calls.push({ url, ...options }); return fetch(url, options); },
  });
  vm.runInContext(source.replaceAll('export function ', 'function ') + `
    restoring = ${restoring};
    globalThis.api = { jobs, enqueue, purgeTransfers, render, install, pickFiles,
      isPurging: () => purging, isRestoring: () => restoring };
  `, context);
  const seed = (id, state = 'error') => {
    const job = { localId: id, id, path: `/${id}.txt`, size: 10, offset: 0, state, message: state };
    context.api.jobs.set(id, job); context.api.render(); return job;
  };
  return { ...context.api, calls, ids, document, seed };
}

test('confirmation refusal leaves transfers and server sessions untouched', async () => {
  const h = harness(() => assert.fail('Unexpected request'), { confirm: false });
  h.seed('existing');
  await h.purgeTransfers();
  assert.equal(h.jobs.size, 1);
  assert.equal(h.calls.length, 0);
});

test('purge removes queued, paused, restored and finished entries, using only session DELETE', async () => {
  const h = harness(async () => response(null, 204));
  for (const state of ['queued', 'paused', 'error', 'complete', 'cancelled', 'skipped']) h.seed(state, state);
  h.seed('local-only', 'queued').id = undefined;
  await h.purgeTransfers();
  assert.equal(h.jobs.size, 0);
  assert.equal(h.ids.get('transfer-panel').hidden, true);
  assert.equal(h.calls.length, 6);
  assert.ok(h.calls.every(call => call.method === 'DELETE' && call.url.startsWith('/api/v1/uploads/')));
});

test('failed cleanup stays visible and retryable; missing sessions count as cleaned', async () => {
  let failed = true;
  const h = harness(async url => url.endsWith('/uncertain') && failed
    ? response({ message: 'Finalisation incertaine' }, 409)
    : response({}, 404));
  h.seed('uncertain'); h.seed('gone');
  await h.purgeTransfers();
  assert.equal(h.jobs.size, 1);
  assert.equal(h.jobs.get('uncertain').state, 'error');
  assert.equal(h.jobs.get('uncertain').message, 'Finalisation incertaine');
  assert.equal(h.ids.get('purge-transfers').disabled, false);
  failed = false;
  await h.purgeTransfers();
  assert.equal(h.jobs.size, 0);
});

test('purge waits for in-flight reservations and never starts queued uploads', async () => {
  const reservations = deferred();
  let nextId = 0;
  const h = harness(async (url, options) => {
    if (options.method === 'POST') { const id = `reserved-${++nextId}`; await reservations.promise; return response({ id }, 201); }
    assert.equal(options.method, 'DELETE'); return response(null, 204);
  });
  for (let i = 0; i < 3; i++) h.enqueue(new Blob(['test']), `/file-${i}.txt`);
  const purge = h.purgeTransfers();
  assert.equal(nextId, 2);
  assert.equal(h.ids.get('purge-transfers').disabled, true);
  await h.purgeTransfers(); // repeated click cannot start a second purge
  reservations.resolve(); await purge;
  assert.equal(h.jobs.size, 0);
  assert.equal(h.calls.filter(call => call.method === 'POST').length, 2);
  assert.equal(h.calls.filter(call => call.method === 'DELETE').length, 2);
});

test('purge aborts a running chunk before cleanup and prevents finalization', async () => {
  const h = harness(async (url, options) => {
    if (options.method === 'POST') return response({ id: 'active' }, 201);
    if (options.method === 'GET') return response({ status: 'active', offset: 0 });
    if (options.method === 'PATCH') return new Promise((resolve, reject) => {
      options.signal.addEventListener('abort', () => reject(new DOMException('Aborted', 'AbortError')), { once: true });
    });
    return response(null, 204);
  });
  h.enqueue(new Blob(['payload']), '/active.txt');
  await until(() => h.calls.some(call => call.method === 'PATCH'));
  await h.purgeTransfers();
  assert.equal(h.jobs.size, 0);
  assert.equal(h.calls.find(call => call.method === 'PATCH').signal.aborted, true);
  assert.ok(!h.calls.some(call => call.url.endsWith('/complete')));
});

test('finalization already in flight finishes before journal cleanup', async () => {
  const completion = deferred();
  const h = harness(async (url, options) => {
    if (url.endsWith('/complete')) { await completion.promise; return response({ status: 'complete' }); }
    if (options.method === 'POST') return response({ id: 'finishing' }, 201);
    if (options.method === 'GET') return response({ status: 'active', offset: 0 });
    return response(null, 204);
  });
  h.enqueue(new Blob([]), '/empty.txt');
  await until(() => h.calls.some(call => call.url.endsWith('/complete')));
  const purge = h.purgeTransfers(); await tick();
  assert.ok(!h.calls.some(call => call.method === 'DELETE'));
  completion.resolve(); await purge;
  assert.equal(h.calls.at(-1).method, 'DELETE');
  assert.equal(h.jobs.size, 0);
});

test('purge closes active and queued conflict dialogs without hanging', async () => {
  const h = harness(async () => response({ message: 'Exists' }, 409));
  h.enqueue(new Blob(['one']), '/one.txt'); h.enqueue(new Blob(['two']), '/two.txt');
  await until(() => h.document.body.children.length === 1);
  await h.purgeTransfers();
  assert.equal(h.jobs.size, 0);
  assert.equal(h.document.body.children.length, 1);
  assert.equal(h.document.body.children[0].removed, true);
});

test('restored sessions are loaded before the purge button is enabled', async () => {
  const listing = deferred();
  const h = harness(async (url, options) => options.method === 'GET'
    ? (await listing.promise, response([{ id: 'previous', path: '/previous', size: 1, offset: 0, status: 'active' }]))
    : response(null, 204), { restoring: true });
  h.install();
  await h.purgeTransfers();
  assert.equal(h.calls.length, 1);
  listing.resolve(); await until(() => !h.isRestoring());
  assert.equal(h.ids.get('purge-transfers').disabled, false);
  await h.ids.get('purge-transfers').onclick();
  assert.equal(h.jobs.size, 0);
  assert.equal(h.calls.at(-1).url, '/api/v1/uploads/previous');
});

test('a folder import awaiting directory creation does not refill the purged queue', async () => {
  const folder = deferred();
  const h = harness(async (url, options) => url === '/api/v1/folders'
    ? (await folder.promise, response({}, 201)) : response(null, 204));
  h.seed('old');
  h.pickFiles('/', true);
  const input = h.document.created.at(-1);
  input.files = [{ name: 'file.txt', webkitRelativePath: 'folder/file.txt' }];
  const importing = input.listeners.change();
  await h.purgeTransfers();
  folder.resolve(); await importing;
  assert.equal(h.jobs.size, 0);
  assert.ok(!h.calls.some(call => call.url === '/api/v1/uploads'));
});
