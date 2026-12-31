/* game-turns.js — alternate actors, spending actions until win or lose.
   const battle = GameTurns.start(['hero','rat'], 2)
   battle.act('hero')
   battle.end('hero')
   battle.finish('win')
   Read current, left and result ('playing', 'win' or 'lose').
*/
;(() => {
  function start(order, actions = 1) {
    if (!Array.isArray(order) || order.length < 2 || new Set(order).size !== order.length ||
        !Array.from(order).every(n => typeof n === 'string' && n.trim()) ||
        !Number.isSafeInteger(actions) || actions < 1)
      throw Error("GameTurns.start(['hero','rat'], 2) needs unique names and a positive action count")
    const names = order.slice()
    let index = 0, left = actions, result = 'playing'
    function check(actor, method) {
      if (result !== 'playing') throw Error('GameTurns.start another fight before acting again')
      if (actor !== names[index]) throw Error('GameTurns: call battle.' + method + '(' + JSON.stringify(names[index]) + ') now')
    }
    function next() {
      index = (index + 1) % names.length
      left = actions
    }
    return {
      get current() { return result === 'playing' ? names[index] : null },
      get left() { return left },
      get result() { return result },
      act(actor) {
        check(actor, 'act')
        if (--left === 0) next()
      },
      end(actor) { check(actor, 'end'); next() },
      finish(outcome) {
        if (result !== 'playing' || !['win', 'lose'].includes(outcome))
          throw Error("GameTurns: call battle.finish('win') or battle.finish('lose') once")
        result = outcome
        left = 0
      },
    }
  }
  globalThis.GameTurns = { start }
})()
