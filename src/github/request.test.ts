import { expect, test } from 'vitest'
import { matches, repositoryRequest } from './request'

const repos = ['lino/boat', 'other/boat', 'lino/boaty'].map(name => ({ name, private: true, about: '' }))

test('a GitHub URL selects only the named account repository', () => {
  const request = 'Audit https://github.com/Lino/Boat.git/'
  expect(repositoryRequest(request)).toBe(true)
  expect(matches(request, repos)).toEqual([repos[0]])
  expect(matches('Open https://github.com/missing/boat', repos)).toEqual([])
  expect(repositoryRequest('https://notgithub.com/lino/boat')).toBe(false)
  expect(repositoryRequest('Use: read_github {"repo":"lino/boat"}')).toBe(false)
})
test('new chat keeps ambiguous names for the person to choose', () => {
  const request = 'I want to work on Boat in my GitHub. Make a full audit.'
  expect(repositoryRequest(request)).toBe(true)
  expect(matches(request, repos)).toEqual(repos.slice(0, 2))
  expect(matches('Open repo lino/boaty', repos)).toEqual([repos[2]])
  expect(repositoryRequest('Review this report')).toBe(false)
})

test('pasted programs and API paths do not launch repository setup', () => {
  const snippet = "\n```html\nindexedDB.open('x'); fetch('/api/call/chats'); https://github.com/lino/boaty\n```"
  expect(repositoryRequest('Write this:' + snippet)).toBe(false)
  expect(repositoryRequest("indexedDB.open('x'); fetch('/api/call/chats')")).toBe(false)
  expect(repositoryRequest('Open lino/boat')).toBe(true)
  expect(matches('Review boat on GitHub' + snippet, repos)).toEqual(repos.slice(0, 2))
})
