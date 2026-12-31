/* game-story.js — dialogue nodes and ordered quest steps.
   const chat = GameStory.talk({hi:{text:'Ready?', choices:{Yes:'go', No:null}}, go:{text:'Go!', choices:{}}}, 'hi')
   chat.choose('Yes')
   const quest = GameStory.quest(['key','door'])
   quest.advance('key')
   quest.blocked(['door'])
   Read chat.text and chat.choices. null ends a talk. quest.next is null
   when done. blocked(available) lists remaining events no longer possible.
*/
;(() => {
  const word = s => typeof s === 'string' && s.trim()
  const record = v => v && typeof v === 'object' && !Array.isArray(v)
  function talk(nodes, first) {
    const exists = id => word(id) && Object.hasOwn(nodes, id)
    if (!record(nodes) || !exists(first) || !Object.entries(nodes).every(([id, n]) =>
      word(id) && word(n?.text) && record(n.choices) &&
      Object.entries(n.choices).every(([label, target]) => word(label) && (target === null || exists(target)))))
      throw Error("GameStory.talk({hi:{text:'Hello', choices:{Bye:null}}}, 'hi') needs a start and valid destinations")
    let at = first
    return {
      get text() { return at === null ? '' : nodes[at].text },
      get choices() { return at === null ? [] : Object.keys(nodes[at].choices) },
      choose(label) {
        if (at === null || !word(label) || !Object.hasOwn(nodes[at].choices, label))
          throw Error('GameStory: call chat.choose(label) with a current choice from chat.choices')
        at = nodes[at].choices[label]
        return at
      },
    }
  }
  function quest(steps) {
    if (!Array.isArray(steps) || !steps.length || !Array.from(steps).every(word))
      throw Error("GameStory.quest(['key','door']) needs an ordered list of steps")
    const remaining = steps.slice()
    return {
      get next() { return remaining[0] ?? null },
      advance(step) {
        if (!remaining.length || step !== remaining[0])
          throw Error('GameStory: call quest.advance(quest.next) only for the current unfinished step')
        remaining.shift()
        return !remaining.length
      },
      blocked(available) {
        if (!Array.isArray(available) || !Array.from(available).every(word))
          throw Error("GameStory: call quest.blocked(['key','door']) with all still possible events")
        return remaining.filter(s => !available.includes(s))
      },
    }
  }
  globalThis.GameStory = { talk, quest }
})()
