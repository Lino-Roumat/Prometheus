function duration(ms: number) {
  const s = Math.max(1, Math.floor(ms / 1000))
  return s < 60 ? `${s} s` : `${Math.floor(s / 60)} min`
}

export const steps = {
  working: 'Working',
  reused: (n: number) => n === 1 ? 'Reused one result' : `Reused ${n} results`,
  worked: 'Used a tool',
  failed: 'Tried something that didn’t work',
  stopped: 'stopped',
  done: (n: number) => n === 1 ? '1 step done' : `${n} steps done`,
  thought: (ms?: number) => ms == null ? 'Thoughts' : `Thought for ${duration(ms)}`,
  thinking: (ms: number) => `Thinking for ${duration(ms)}`,
}
