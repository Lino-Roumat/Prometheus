/* game-save.js — separate run and permanent progress in localStorage.
   const slot = GameSave.open('caves')
   const run = slot.run.load({floor:1, hero:{hp:10}})
   slot.run.save(run)
   const progress = slot.progress.load({xp:0})
   slot.progress.save({xp:progress.xp + 1})
   Use JSON objects. load fills missing fields recursively. run.clear()
   starts over without losing progress. Broken saves throw and stay intact.
*/
;(() => {
  const record = v => v !== null && typeof v === 'object' && !Array.isArray(v)
  function encode(value) {
    try {
      if (record(value)) return JSON.stringify(value, (_, v) => {
        if (['undefined','function','symbol'].includes(typeof v) || (typeof v === 'number' && !Number.isFinite(v)))
          throw Error()
        return v
      })
    } catch { /* give the caller a copyable example */ }
    throw Error('GameSave: use slot.run.save({hp:10}) or slot.run.load({hp:10}) with a JSON object')
  }
  function fill(defaults, saved) {
    if (!record(defaults) || !record(saved)) return saved
    for (const [k, v] of Object.entries(saved)) {
      Object.defineProperty(defaults, k, {
        value: Object.hasOwn(defaults, k) ? fill(defaults[k], v) : v,
        enumerable: true, configurable: true, writable: true,
      })
    }
    return defaults
  }
  function open(name) {
    if (typeof name !== 'string' || !name.trim()) throw Error("GameSave.open('caves') needs a unique game name")
    function slot(kind) {
      const key = 'game:' + name + ':' + kind
      function access(method, data) {
        try {
          return method === 'setItem' ? localStorage.setItem(key, data) : localStorage[method](key)
        } catch (cause) {
          throw Error('GameSave: allow localStorage and check space before using slot.' + kind, { cause })
        }
      }
      return {
        load(defaults = {}) {
          const base = JSON.parse(encode(defaults))
          const raw = access('getItem')
          if (raw === null) return base
          try {
            const saved = JSON.parse(raw)
            if (record(saved)) return fill(base, saved)
          } catch { /* preserve original */ }
          throw Error('GameSave: unreadable ' + key + '. Recover a JSON object before calling load() again')
        },
        save(value) { access('setItem', encode(value)) },
        clear() { access('removeItem') },
      }
    }
    return { run: slot('run'), progress: slot('progress') }
  }
  globalThis.GameSave = { open }
})()
