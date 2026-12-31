import { readFileSync } from 'node:fs'
import { createContext, runInContext } from 'node:vm'
import { strict as assert } from 'node:assert'
import { expect, test, vi } from 'vitest'
import { pieces, withLibraries } from '../panel/libraries'
import { alone } from './alone'

function play(names: string, script: string) {
  const data = new Map<string, string>()
  const localStorage = {
    getItem: (k: string) => data.get(k) ?? null,
    setItem: (k: string, v: string) => data.set(k, v),
    removeItem: (k: string) => data.delete(k),
  }
  const world = createContext({ assert, localStorage })
  for (const name of names.split(' ')) {
    const source = readFileSync(`libraries/pieces/${name}.js`, 'utf8')
    const before = new Set(Object.keys(world))
    runInContext(source, world)
    expect(Object.keys(world).filter(k => !before.has(k))).toEqual(['Game' + name[0]!.toUpperCase() + name.slice(1)])
    const example = source.split('*/')[0]!.split('\n').slice(1).filter(line => /^   (const |Game|\w+\.)/.test(line)).join('\n')
    expect(example).toContain('const ')
    runInContext(`{ ${example} }`, world)
    data.clear()
  }
  return runInContext(script, world, { timeout: 10000 })
}

test('every seed has walkable stairs and loot even with every enemy fixed in place', () => {
  play('map', `
    assert.throws(() => GameMap.create(), /GameMap.create/)
    assert.throws(() => GameMap.reachable(['.', '..']), /GameMap.reachable/)
    assert(!GameMap.reachable(['Sg>'], [0,0], [2,0], '#g'))
    assert(GameMap.reachable(['Sg>', '...'], [0,0], [2,0], '#g'))
    assert.notDeepEqual(GameMap.create(1), GameMap.create(2))
    for (let seed = 0; seed < 1000; seed++) {
      const map = GameMap.create(seed)
      assert.deepEqual(map, GameMap.create(seed))
      const {rows, start, exit, items, enemies} = map
      assert(items.length && enemies.length)
      assert.equal(rows[start[1]][start[0]], 'S')
      assert.equal(rows[exit[1]][exit[0]], '>')
      for (const p of [exit, ...items]) assert(GameMap.reachable(rows,start,p,'#E'), seed + ' blocked')
      for (const [x,y] of items) assert.equal(rows[y][x], '*')
      for (const [x,y] of enemies) {
        assert.equal(rows[y][x], 'E')
        assert(GameMap.reachable(rows,start,[x,y]))
        assert([[x-1,y],[x+1,y],[x,y-1],[x,y+1]].some(p => GameMap.reachable(rows,start,p,'#E')))
      }
    }
  `)
}, 15000)

test('actions belong to the current actor and stop on either result', () => {
  play('turns', `
    for (const result of ['win','lose']) {
      const b = GameTurns.start(['a','b'],2)
      assert.throws(() => b.act('b'), /GameTurns.*act/)
      b.act('a')
      assert.equal(b.left,1)
      b.act('a')
      assert.equal(b.current,'b')
      b.end('b')
      assert.equal(b.current,'a')
      b.finish(result)
      assert.equal(b.result,result)
      assert.equal(b.current,null)
      assert.throws(() => b.act('a'), /GameTurns/)
    }
  `)
})

test('armor, healing and poison expire at the right time', () => {
  play('fight', `
    const a = GameFight.create(8,3)
    assert.equal(a.hit(2),8)
    assert.equal(a.hit(4),7)
    a.effect('poison',-2,2)
    assert.deepEqual([a.tick(),a.tick(),a.tick(),a.heal(99),a.hit(40)], [5,3,3,8,0])
    assert(!a.alive)
    assert.throws(() => a.effect('bad',1,-1), /GameFight.*effect/)
  `)
})

test('every card exists exactly once even after exhausted draws and reshuffles', () => {
  play('deck', `
    const ids = Array.from({length:31}, (_,i) => i)
    const deck = GameDeck.create(ids,5)
    assert.equal(deck.hand.length,5)
    deck.hand.pop()
    deck.pile.push(20)
    const check = () => assert.deepEqual([...deck.pile,...deck.discards,...deck.hand].sort((a,b)=>a-b), ids)
    check()
    for (let i=0; i<2500; i++) {
      deck.discard(i % deck.hand.length)
      check()
      deck.draw(i % 7 + 1)
      check()
    }
    assert.equal(deck.draw(99).length,0)
    assert.throws(() => deck.discard(-1), /GameDeck.*discard/)
    check()
  `)
})

test('gear swaps and selling conserve inventory and gold', () => {
  play('items', `
    const b = GameItems.create(5)
    assert(!b.buy('axe',6))
    assert(b.buy('axe',5))
    b.equip('hand','axe')
    b.loot([{name:'bow',rarity:'epic'}])
    b.equip('hand','bow')
    assert.deepEqual(b.inventory,['axe'])
    b.sell('bow',2)
    assert.deepEqual(b.equipment,{})
    assert.equal(b.gold,2)
    assert.throws(() => b.sell('bow',2), /GameItems.*sell/)
    assert.throws(() => b.loot([]), /GameItems.*loot/)
  `)
})

test('broken dialogue and impossible quests report the problem', () => {
  play('story', `
    assert.throws(() => GameStory.talk({a:{text:'?',choices:{Yes:'b'}}},'a'), /GameStory.talk/)
    const q = GameStory.quest(['key','bridge','cave'])
    assert.throws(() => q.advance('bridge'), /GameStory.*advance/)
    q.advance('key')
    assert.deepEqual(q.blocked(['cave']),['bridge'])
  `)
})

test('old saves keep nested values and progress survives a fresh run', () => {
  play('save', `
    const s = GameSave.open('rpg')
    s.progress.save({xp:4})
    s.run.save({hero:{mana:0},lost:false})
    const defaults = {hero:{mana:5,hp:3},lost:true}
    assert.deepEqual(s.run.load(defaults),{hero:{mana:0,hp:3},lost:false})
    assert.equal(defaults.hero.mana,5)
    assert.throws(() => s.run.save({hp:undefined}), /GameSave.*save/)
    s.run.clear()
    assert.equal(s.progress.load().xp,4)
    localStorage.setItem('game:rpg:run','{')
    assert.throws(() => s.run.load(), /GameSave.*load/)
    assert.equal(localStorage.getItem('game:rpg:run'),'{')
  `)
})

test('a shared page embeds each selected script once and runs offline', async () => {
  const scripts = pieces.map(name => `<script src="./${name}.js"></script>`).join('')
  expect(withLibraries(scripts + scripts).marks).toBe(pieces.map(name => `<script library="${name}"></script>`).join(''))
  vi.stubGlobal('fetch', async (path: string) => new Response(readFileSync('libraries/pieces/' + path.split('game-')[1])))
  try {
    const html = await alone('<script src="game-deck.js"></script><script>GameDeck.create([1]).hand[0]</script>')
    expect(html).not.toContain('src=')
    expect(runInContext([...html.matchAll(/<script>([\s\S]*?)<\/script>/g)].map(m => m[1]).join('\n'), createContext())).toBe(1)
  } finally { vi.unstubAllGlobals() }
})

// Tiny text games. Each script plays to the end twice, with a balance change.
for (const difficulty of [1, 2]) {
  test('dungeon crawler, floor ' + difficulty, () => {
    play('map fight items', `
      const {rows,start,exit,items} = GameMap.create(${difficulty})
      const hero = GameFight.create(12), bag = GameItems.create()
      let pos = start
      function walk(goal) {
        const paths = [[pos]], seen = new Set([String(pos)])
        for (const path of paths) {
          const [x,y] = path.at(-1)
          if (String([x,y]) === String(goal)) {
            for (const [a,b] of path.slice(1)) {
              assert.equal(Math.abs(pos[0]-a)+Math.abs(pos[1]-b),1)
              pos = [a,b]
              if (rows[b][a] === 'E') hero.hit(${difficulty})
            }
            return
          }
          for (const p of [[x+1,y],[x-1,y],[x,y+1],[x,y-1]]) {
            if (rows[p[1]][p[0]] !== '#' && !seen.has(String(p))) {
              paths.push([...path,p])
              seen.add(String(p))
            }
          }
        }
        assert.fail('trapped')
      }
      walk(items[0])
      bag.add('key')
      walk(exit)
      assert(hero.alive && bag.inventory.includes('key') && rows[pos[1]][pos[0]] === '>')
    `)
  })
  test('card duel, rival ' + difficulty, () => {
    play('deck turns fight', `
      const cards = GameDeck.create([2,3],1), duel = GameTurns.start(['me','foe'])
      const me = GameFight.create(8), foe = GameFight.create(6 * ${difficulty})
      while (duel.current) {
        if (duel.current === 'me') {
          foe.hit(cards.discard(0))
          cards.draw()
        } else me.hit(1)
        if (!foe.alive || !me.alive) duel.finish(me.alive ? 'win':'lose')
        else duel.act(duel.current)
      }
      assert.equal(duel.result,'win')
    `)
  })
  test('RPG, toll ' + difficulty, () => {
    play('story items fight', `
      const npc = GameStory.talk({gate:{text:'Pay?',choices:{Pay:'cave',Leave:null}}, cave:{text:'A beast!',choices:{Fight:null}}},'gate')
      const q = GameStory.quest(['pass','beast']), bag = GameItems.create(2), beast = GameFight.create(3)
      assert(bag.buy('pass',${difficulty}))
      assert.equal(npc.choose('Pay'),'cave')
      q.advance(bag.inventory[0])
      npc.choose('Fight')
      beast.hit(3)
      assert(!beast.alive && q.advance('beast') && q.next === null)
    `)
  })
  test('rogue-lite, boss ' + difficulty, () => {
    play('map save fight', `
      function run(seed) {
        const slot = GameSave.open('tower')
        const {power} = slot.progress.load({power:1})
        const floor = GameMap.create(seed), boss = GameFight.create(2 * ${difficulty})
        slot.run.save({seed})
        assert(GameMap.reachable(floor.rows,floor.start,floor.exit,'#E'))
        boss.hit(power)
        if (boss.alive) slot.progress.save({power:power+3})
        slot.run.clear()
        return boss.alive ? 'lose':'win'
      }
      assert.equal(run(17),'lose')
      assert.equal(run(18),'win')
    `)
  })
}
