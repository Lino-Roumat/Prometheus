import { expect, test } from 'vitest'
import { changed, swapsOf, written } from './edits'

const one = (find: string, put: string) => `<<<<<<< SEARCH\n${find}\n=======\n${put}\n>>>>>>> REPLACE`
const after = (content: string, edit: string) => changed(content, swapsOf(edit, true)!)
const PAGE = '<style>\n  p { color: red }\n</style>\n<body>\n  <p>One</p>\n  <button>Go</button>\n\n  <p>Two</p>\n</body>'

test('only the lines that are named become different', () => {
  expect(after(PAGE, one('  p { color: red }', '  p { color: blue }'))).toBe(PAGE.replace('red', 'blue'))
  expect(after(PAGE, `${one('  <p>One</p>', '  <p>1</p>')}\n${one('  <p>Two</p>', '  <p>2</p>\n  <p>3</p>')}`)).toBe(PAGE.replace('One', '1').replace('Two</p>', '2</p>\n  <p>3</p>'))
  expect(after(PAGE, one('  <button>Go</button>\n\n  <p>Two</p>', ''))).toBe(PAGE.replace('  <button>Go</button>\n\n  <p>Two</p>\n', ''))
})

test('blank lines and how far lines are indented don’t matter, and stay as they are there', () => {
  expect(after(PAGE, one('<button>Go</button>\n<p>Two</p>', '<button>Start</button>\n<p>\n  Two\n</p>'))).toBe(PAGE.replace('  <button>Go</button>\n\n  <p>Two</p>', '  <button>Start</button>\n  <p>\n    Two\n  </p>'))
  expect(after(PAGE, one('        <p>One</p>', '        <p>\n          1\n        </p>'))).toBe(PAGE.replace('<p>One</p>', '<p>\n    1\n  </p>'))
})

test('a part of a line', () => {
  expect(after(PAGE, one('color: red', 'color: blue'))).toBe(PAGE.replace('red', 'blue'))
})

test('a part of a line never lies inside of a longer word or number', () => {
  for (const [there, find] of [['let cost = 100;', 'cost = 10'], ['let maxhp = 10;', 'hp = 10'], ['let x = 1.5', 'x = 1'], ['let x = 21.5', '5'], ['p { max-width: 9px }', 'width: 9px'], ['let größe = 1', 'e = 1']] as const)
    expect(after(there, one(find, 'new')), there).toBeNull()
  // the longer one is no second place
  expect(after('let cost = 100; let b = cost = 10;', one('cost = 10', 'cost = 25'))).toBe('let cost = 100; let b = cost = 25;')
  expect(after('hero.hp = 10; go()', one('hp = 10', 'hp = 20'))).toBe('hero.hp = 20; go()')
  expect(after('f(a-1)', one('a-1', 'a+1'))).toBe('f(a+1)')
})

test('lines of a file from Windows keep their ends', () => {
  expect(after('a\r\nb\r\nc', one('b', 'x\ny'))).toBe('a\r\nx\r\ny\r\nc')
  expect(after('a\r\nlet b = 1\r\nc', one('b = 1', 'b = 2'))).toBe('a\r\nlet b = 2\r\nc')
  expect(after('a\nb\r\nc', one('a', 'x'))).toBe('x\nb\r\nc')
})

test('nothing is guessed', () => {
  expect(after(PAGE, one('  <p>Three</p>', '  <p>3</p>'))).toBeNull()
  expect(after('a\nb\na', one('a', 'c'))).toBeNull()
  expect(after('a\nb\n  a', one('  a', '  c'))).toBe('a\nb\n  c')
  expect(after(PAGE, one('', 'x'))).toBeNull()
  expect(after(PAGE, one('  <p>One</p>', '  <p>1</p>\n  <!-- ... rest of the page stays the same -->'))).toBeNull()
  // a mark is missing between two of them
  expect(after(PAGE, one('  <p>One</p>', '  <p>1</p>\n=======\n  <p>2</p>'))).toBeNull()
  // one of two fits, and half a change could break it
  expect(after(PAGE, `${one('  <p>One</p>', '  <p>1</p>')}\n${one('  <p>Three</p>', '  <p>3</p>')}`)).toBeNull()
})

test('a change that is there already changes nothing', () => {
  expect(after(PAGE.replace('One', '1'), one('  <p>One</p>', '  <p>1</p>'))).toBe(PAGE.replace('One', '1'))
})

test('the marks as models write them', () => {
  expect(swapsOf('<<<<<<< SEARCH\na\n=======\nb', true)).toEqual([{ find: 'a', put: 'b' }])
  expect(swapsOf('<<<<<< ORIGINAL\na\n======\nb\n>>>>>> UPDATED\n\n<<<<<< ORIGINAL\nc\n======\nd\n>>>>>> UPDATED', true)).toEqual([{ find: 'a', put: 'b' }, { find: 'c', put: 'd' }])
  expect(swapsOf('<<<<<<< HEAD\na\n=======\nb\n>>>>>>> main', true)).toBeNull()
  expect(swapsOf('a\n=======\nb', true)).toBeNull()
  // it can't be known yet
  expect(['', '<', '<<<<<<<', '<<<<<<< SEAR'].map((s) => swapsOf(s, false))).toEqual([[], [], [], []])
  expect(swapsOf('<!doctype', false)).toBeNull()
})

test('a change without its first mark still goes in, and a page never turns into its lines', () => {
  const bare = (find: string, put: string) => `${find}\n=======\n${put}\n>>>>>>> REPLACE`
  expect(after(PAGE, bare('  <p>One</p>', '  <p>1</p>'))).toBe(PAGE.replace('One', '1'))
  // only the first of them has it, and only the second one
  const both = PAGE.replace('One', '1').replace('Two', '2')
  expect(after(PAGE, `${one('  <p>One</p>', '  <p>1</p>')}\n\n${bare('  <p>Two</p>', '  <p>2</p>')}`)).toBe(both)
  expect(after(PAGE, `${bare('  <p>One</p>', '  <p>1</p>')}\n${one('  <p>Two</p>', '  <p>2</p>')}`)).toBe(both)
  // words around it are no part of a change
  expect(after(PAGE, `${one('  <p>One</p>', '  <p>1</p>')}\nThat is all.\n${one('  <p>Two</p>', '  <p>2</p>')}\n=======\n`)).toBe(both)
  // what isn't in it is said to the model, and not forgotten
  expect(after(PAGE, `${one('  <p>One</p>', '  <p>1</p>')}\n${bare('  <p>Three</p>', '  <p>3</p>')}`)).toBeNull()
  // without a clear end it can be anything, such as a heading or what git writes
  for (const words of ['Title\n=======\nWords', 'a\n=======\nb\n>>>>>>>', 'a\n=======\nb\n>>>>>>> main', '=======\nb\n>>>>>>> REPLACE']) expect(swapsOf(words, true), words).toBeNull()
})

test('the mark that ends a linked file is not a part of it', () => {
  const swaps = swapsOf('<<<<<<< SEARCH\n<p>one</p>\n</file>\n\n=======\n<p>two</p>\n</file>\n>>>>>>> REPLACE', true)!
  expect(changed('<h1>Hi</h1>\n<p>one</p>', swaps)).toBe('<h1>Hi</h1>\n<p>two</p>')
  // in a file that really holds one it stays
  expect(swapsOf('<<<<<<< SEARCH\n<file a="1">\n</file>\n=======\nx\n>>>>>>> REPLACE', true)![0]!.find).toBe('<file a="1">\n</file>')
})

test('a change is there while it is being written, and says which lines are new', () => {
  const code = 'one\ntwo\nthree\nfour'
  const now = (text: string) => written(code, swapsOf(text, false) ?? [])
  expect(now('<<<<<<< SEARCH\ntwo')).toBeNull()
  expect(now('<<<<<<< SEARCH\ntwo\n=======\n2\n2b')).toEqual({ content: 'one\n2\n2b\nthree\nfour', from: 1, to: 3 })
  // the first one stays, also while the next has no place yet
  const first = '<<<<<<< SEARCH\ntwo\n=======\n2\n>>>>>>> REPLACE\n<<<<<<< SEARCH\n'
  expect(now(`${first}fo`)).toEqual({ content: 'one\n2\nthree\nfour', from: 1, to: 2 })
  expect(now(`${first}four\n=======\n4`)).toEqual({ content: 'one\n2\nthree\n4', from: 3, to: 4 })
})
