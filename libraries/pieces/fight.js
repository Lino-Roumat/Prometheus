/* game-fight.js — armor reduces hits. Effects bypass armor for N ticks.
   const hero = GameFight.create(12, 2)
   hero.hit(5)
   hero.effect('poison', -2, 3)
   hero.tick()
   hero.heal(1)
   Read hp, max, armor, alive and effects. Positive effects heal.
*/
;(() => {
  const count = n => Number.isSafeInteger(n) && n >= 0
  function create(max, armor = 0) {
    if (!count(max) || !max || !count(armor)) throw Error('GameFight.create(12, 2) needs positive health and nonnegative armor')
    let hp = max
    const effects = new Map()
    function change(amount) {
      hp = Math.min(max, Math.max(0, hp + amount))
      return hp
    }
    return {
      max, armor,
      get hp() { return hp },
      get alive() { return hp > 0 },
      get effects() { return Array.from(effects.values(), e => ({ ...e })) },
      hit(damage) {
        if (!count(damage)) throw Error('GameFight: call hero.hit(5) with nonnegative damage')
        return change(-Math.max(0, damage - armor))
      },
      heal(amount) {
        if (!count(amount)) throw Error('GameFight: call hero.heal(3) with a nonnegative amount')
        return change(amount)
      },
      effect(name, amount, turns) {
        if (typeof name !== 'string' || !name.trim() || !Number.isSafeInteger(amount) || !amount || !count(turns) || !turns)
          throw Error("GameFight: call hero.effect('poison', -2, 3) with a name, signed health change and positive turns")
        effects.set(name, { name, amount, turns })
      },
      tick() {
        for (const e of effects.values()) {
          change(e.amount)
          if (--e.turns === 0) effects.delete(e.name)
        }
        return hp
      },
    }
  }
  globalThis.GameFight = { create }
})()
