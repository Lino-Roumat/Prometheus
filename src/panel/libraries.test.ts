import { expect, test } from 'vitest'
import { importsOf, knownAt, withLibraries } from './libraries'

test('the addresses models write from habit', () => {
  const is = (address: string) => knownAt(address)?.is
  for (const [address, library] of Object.entries({
    'https://cdn.tailwindcss.com': 'tailwind',
    'https://cdn.tailwindcss.com?plugins=forms': 'tailwind',
    'https://cdn.jsdelivr.net/npm/@tailwindcss/browser@4': 'tailwind',
    'https://cdn.jsdelivr.net/npm/chart.js': 'chart',
    'https://cdnjs.cloudflare.com/ajax/libs/Chart.js/3.9.1/chart.min.js': 'chart',
    'https://cdnjs.cloudflare.com/ajax/libs/three.js/r128/three.min.js': 'three',
    'https://unpkg.com/three@0.160.0/build/three.module.js': 'three',
    'https://unpkg.com/react@18/umd/react.production.min.js': 'react',
    'https://unpkg.com/react-dom@18/umd/react-dom.development.js': 'react-dom',
    'https://esm.sh/react-dom@18.2.0/client': 'react-dom',
    'https://esm.sh/v135/recharts@2': 'recharts',
    'https://unpkg.com/@babel/standalone/babel.min.js': 'react',
    '//d3js.org/d3.v7.min.js': 'd3',
    'https://cdnjs.cloudflare.com/ajax/libs/font-awesome/6.4.0/css/all.min.css': 'fontawesome',
    'https://kit.fontawesome.com/abc.js': 'fontawesome',
    'react/jsx-runtime': 'react/jsx-runtime',
    'd3-scale': 'd3',
    'https://cdn.jsdelivr.net/npm/phaser@3.80.1/dist/phaser.min.js': 'phaser',
    'https://cdnjs.cloudflare.com/ajax/libs/phaser/3.60.0/phaser.min.js': 'phaser',
    '//cdn.jsdelivr.net/npm/phaser@4': 'phaser',
    './game-fight.js': 'game-fight',
    three: 'three',
  })) expect(is(address), address).toBe(library)
  for (const address of ['https://example.com/react.js', './react.js', '/three.js', 'https://cdn.jsdelivr.net/npm/pixi.js@8', 'lib/game-kit.js', 'constructor', 'vue', '@/components/ui/card']) expect(is(address), address).toBeUndefined()
})

test('what a script imports', () => {
  const code = `import React, { useState, useEffect as after } from "react"
import * as THREE from 'three'; import 'x.css'
import {
  Sun,
  type Moon,
} from 'lucide-react'
const later = await import('d3')
const no = "import { a } from 'b'"`
  expect(importsOf(code)).toEqual([
    { from: 'react', names: ['useState', 'useEffect'] }, { from: 'three', names: [] }, { from: 'x.css', names: [] },
    { from: 'lucide-react', names: ['Sun', 'Moon'] }, { from: 'd3', names: [] },
  ])
})

test('a page loses the addresses and keeps its lines', () => {
  const page = `<head>
<script src="https://cdn.jsdelivr.net/npm/chart.js"></script>
<link href="https://fonts.googleapis.com/css2?family=Inter" rel="stylesheet">
<script
  src="https://example.com/other.js"></script>
</head>`
  const { marks, html } = withLibraries(page)
  expect(marks).toBe('<script library="chart"></script>')
  expect(html).toBe(page.replace(/<script src.*<\/script>/, '').replace(/<link.*>/, ''))
})

test('a page that imports what it needs', () => {
  const { marks, html } = withLibraries(`<script type="importmap">{"imports":{"three":"https://unpkg.com/three@0.128.0/build/three.module.js","three/addons/":"https://unpkg.com/three@0.128.0/examples/jsm/"}}</script>
<script type="module">import * as THREE from 'three'
import { OrbitControls } from 'three/addons/controls/OrbitControls.js'</script>`)
  expect(marks).toContain('<script library="three"></script><script>__prometheus.oldThree()</script><script library="modules">')
  expect(marks).toContain('"three/addons/controls/OrbitControls.js":{"is":"three","names":["OrbitControls"]}')
  expect(html).not.toContain('importmap')
})

test('nothing is brought in for a page that needs nothing', () => {
  const page = '<!doctype html><p>1</p><script>let a = 1</script>'
  expect(withLibraries(page)).toEqual({ marks: '', html: page })
})

test('the ready sprites come without the line that asks for them', () => {
  const marks = (code: string) => withLibraries(`<canvas></canvas><script>${code}</script>`).marks
  for (const code of ["pen.drawImage(sprite('knight'), 0, 0)", 'img.src = sprite.url("bat")', "sprite.instead({ '👺': 'goblin' })"]) expect(marks(code)).toBe('<script library="ready-sprites"></script>')
  // others mean something of their own by it
  for (const code of ["this.add.sprite(1, 2, 'hero')", "const sprite = (n) => n; sprite('a')", "function sprite(n) {} sprite('a')", "drawSprite('a')", 'sprite(x)']) expect(marks(code)).toBe('')
  expect(withLibraries(`<script src="game-kit.js"></script><script>sprite('bat')</script>`).marks).not.toContain('ready-sprites')
})

test('the ready sounds come without the line that asks for them', () => {
  const marks = (code: string) => withLibraries(`<canvas></canvas><script>${code}</script>`).marks
  for (const code of ["sound('coin')", "music('dungeon')", "if (won) { readySound('win') }", "sound.make('zap', [1, , 900])"]) expect(marks(code)).toBe('<script library="ready-sounds"></script>')
  for (const code of ["this.sound.play('coin')", "const sound = (n) => n; sound('a')", "function music(n) {} music('a')", "playSound('coin')", 'sound(x)']) expect(marks(code)).toBe('')
  expect(withLibraries(`<script src="game-kit.js"></script><script>sound('coin')</script>`).marks).not.toContain('ready-sounds')
})

test('old pages show only a readable notice, leaving unrelated games and source alone', () => {
  for (const original of [
    '<script src="./lib/game-kit.js?v=1"></script><script>throw Error()</script>',
    '<script>makeGame({})</script>',
  ]) {
    const { html, marks } = withLibraries(original)
    expect(marks).toBe('')
    expect(html).toContain('older engine')
    expect(html).not.toContain('<script')
  }
  for (const own of [
    '<script>function makeGame() {} makeGame({})</script>',
    '<script>studio.makeGame({})</script>',
    '<!-- <script src="game-kit.js"></script><script src="game-map.js"></script> -->',
  ]) expect(withLibraries(own)).toEqual({ html: own, marks: '' })
})
