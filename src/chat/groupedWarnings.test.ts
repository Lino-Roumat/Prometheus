import { expect, test } from 'vitest'
import { filesWarnings } from './groupedWarnings'

const project = 'The project’s files are longer than the model’s memory, so only the parts closest to your question were read.'
const attachment = 'What you added is longer than the model’s memory, so only the parts closest to your question were read.'

test('repeated project warnings appear once while distinct warnings remain with their parts', () => {
  const records = [
    { filesLeft: { partial: 4, pictures: 0 } },
    { filesLeft: { partial: 4, attached: 1, pictures: 1 } },
    { filesLeft: { partial: 7, pictures: 2 } },
    { filesLeft: { partial: 4, attached: 1, pictures: 1 } },
    { filesLeft: null },
  ]
  expect(filesWarnings(records)).toEqual([
    project, `${attachment} 1 picture in the project could not be shown to this model.`,
    '2 pictures in the project could not be shown to this model.', '', '',
  ])
  // An independent answer and a reload do not inherit another turn's set.
  expect(filesWarnings([records[0]!])).toEqual([project])
  expect(filesWarnings(records)).toEqual(filesWarnings(records))
})
