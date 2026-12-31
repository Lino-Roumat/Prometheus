/* game-items.js — inventory, gear, shop and weighted drops.
   const bag = GameItems.create(10)
   bag.buy('sword', 4)
   bag.equip('hand', 'sword')
   bag.loot([{name:'gem', rarity:'rare'}, {name:'bread', rarity:'common'}])
   buy returns false if short of gold. sell(name,price) unequips sold gear.
   Read gold, inventory and equipment. earn(amount), add(name), unequip(slot).
*/
;(() => {
  const valid = n => Number.isSafeInteger(n) && n >= 0
  const word = s => typeof s === 'string' && s.trim()
  const weights = { common: 75, rare: 20, epic: 4, legendary: 1 }
  function create(gold = 0) {
    if (!valid(gold)) throw Error('GameItems.create(10) needs nonnegative gold')
    const inventory = [], slots = new Map()
    function add(name) {
      if (!word(name)) throw Error("GameItems: call bag.add('bread') with an item name")
      inventory.push(name)
    }
    function earn(amount) {
      if (!valid(amount) || !valid(gold + amount)) throw Error('GameItems: call bag.earn(5) with a safe nonnegative amount')
      gold += amount
    }
    function unequip(slot) {
      if (!slots.has(slot)) throw Error("GameItems: call bag.unequip('hand') with an occupied slot")
      inventory.push(slots.get(slot))
      slots.delete(slot)
    }
    return {
      get inventory() { return inventory.slice() },
      get equipment() { return Object.fromEntries(slots) },
      get gold() { return gold },
      add, earn, unequip,
      equip(slot, name) {
        const i = inventory.indexOf(name)
        if (!word(slot) || i < 0) throw Error("GameItems: call bag.equip('hand', 'sword') with an item in inventory")
        if (slots.has(slot)) unequip(slot)
        slots.set(slot, inventory.splice(i, 1)[0])
      },
      buy(name, price) {
        if (!word(name) || !valid(price)) throw Error("GameItems: call bag.buy('bread', 2) with a name and nonnegative price")
        if (price > gold) return false
        add(name)
        gold -= price
        return true
      },
      sell(name, price) {
        const i = inventory.indexOf(name)
        const slot = [...slots].find(([, item]) => item === name)
        if ((i < 0 && !slot) || !valid(price) || !valid(gold + price))
          throw Error("GameItems: call bag.sell('bread', 2) with an owned item and safe nonnegative price")
        if (i >= 0) inventory.splice(i, 1)
        else slots.delete(slot[0])
        gold += price
      },
      loot(table) {
        if (!Array.isArray(table) || !table.length || !Array.from(table).every(e => word(e?.name) && word(e.rarity) && Object.hasOwn(weights, e.rarity)))
          throw Error("GameItems: call bag.loot([{name:'gem', rarity:'rare'}]) using common, rare, epic or legendary")
        let pick = Math.random() * table.reduce((sum, e) => sum + weights[e.rarity], 0)
        const entry = table.find(e => (pick -= weights[e.rarity]) < 0)
        add(entry.name)
        return entry
      },
    }
  }
  globalThis.GameItems = { create }
})()
