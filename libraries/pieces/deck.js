/* game-deck.js — shuffle, deal an opening hand and refill from discards.
   const cards = GameDeck.create(['sun','moon','star'], 2)
   cards.discard(0)
   const drawn = cards.draw(1)
   hand, pile and discards are snapshots. draw returns only available cards.
*/
;(() => {
  function create(cards, opening = 1) {
    if (!Array.isArray(cards) || !cards.length || Array.from(cards).some(c => c == null) ||
        !Number.isSafeInteger(opening) || opening < 0 || opening > cards.length)
      throw Error("GameDeck.create(['sun','moon'], 1) needs cards and an opening hand size from 0 to the deck size")
    const pile = [], hand = [], discards = cards.slice()
    function refill() {
      while (discards.length) pile.push(discards.pop())
      for (let i = pile.length - 1; i > 0; i--) {
        const j = Math.floor(Math.random() * (i + 1))
        ;[pile[i], pile[j]] = [pile[j], pile[i]]
      }
    }
    function draw(count = 1) {
      if (!Number.isSafeInteger(count) || count < 1) throw Error('GameDeck: call cards.draw(1) with a positive count')
      const drawn = []
      while (drawn.length < count && (pile.length || discards.length)) {
        if (!pile.length) refill()
        const card = pile.pop()
        drawn.push(card)
        hand.push(card)
      }
      return drawn
    }
    refill()
    if (opening) draw(opening)
    return {
      draw,
      get pile() { return pile.slice() },
      get hand() { return hand.slice() },
      get discards() { return discards.slice() },
      discard(index) {
        if (!Number.isSafeInteger(index) || index < 0 || index >= hand.length)
          throw Error('GameDeck: call cards.discard(0) with an existing hand index')
        const [card] = hand.splice(index, 1)
        discards.push(card)
        return card
      },
    }
  }
  globalThis.GameDeck = { create }
})()
