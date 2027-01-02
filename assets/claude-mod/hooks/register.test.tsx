// `claude plugin test <this folder's parent>`
import { expect, test } from 'claude-code/testing'

const SVG = '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10" preserveAspectRatio="none"><rect width="10" height="10" fill="#1e163f"/></svg>'
const look = (tint: string) => ({
  args: { overrideColorScheme: 'dark', backdrop: { scene: 'ivy-water', glass: { tint, opacity: 0.53, blur: 6 } }, style: { UserMessage: { backgroundColor: '#3d457f', color: '#d8eefb', radius: 18 } } },
  water: { x: 0.15, y: 0.06, w: 0.55, h: 0.74, ratio: 1.7, flow: 0.13, day: 0 },
  svg: SVG,
})
const BACKDROP = { plugin: 'ivy-look', component: 'Backdrop', requestId: 'backdrop', props: { scene: 'ivy-water', plugin: 'ivy-look', glass: { blur: 6, tint: '#080611', opacity: 0.53 } } } as const

test('a chat opens dressed, hears of changes on the line, and undresses', async ($, on) => {
  let now: object = { inside: true, rev: '1', beat: 1_000_000, port: 5000 }
  const told: string[] = []
  const asked: string[] = []
  const later: (() => void)[] = []
  // What the line answers, one after the other; undefined: nobody there.
  const answers: (object | undefined)[] = []
  on('fs.read', (_, e) => {
    const name = e.path.split(/[\\/]/).pop()
    return { value: JSON.stringify(name === 'where.json' ? { folder: 'C:/look' } : name === 'now.json' ? now : look('#080611')) }
  })
  on('clock.now', () => ({ value: 1_000_000 }))
  // A round on the line is let go by hand, one at a time.
  on('clock.after', () => new Promise(done => later.push(() => done({ value: undefined }))))
  on('http.fetch', (_, e) => {
    asked.push(e.url)
    const a = answers.shift()
    if (a === undefined) {
      throw new Error('nobody there')
    }
    return { value: { ok: true, status: 200, headers: {}, text: JSON.stringify(a) } }
  })
  on('theme.set', (_, e) => {
    told.push(JSON.stringify(e).match(/"tint":"(#\w+)"/)?.[1] ?? 'set')
    return { value: { isDrawn: true, requestId: 'backdrop' } }
  })
  on('theme.clear', () => {
    told.push('clear')
    return { value: { isDrawn: false, reason: 'cleared' } }
  })
  on('session.start', (_, e) => ({ cwd: e.cwd }))
  const round = async () => {
    const n = later.length
    later.shift()?.()
    for (let i = 0; i < 200 && later.length < n; i++) {
      await new Promise(r => setTimeout(r, 2))
    }
  }

  await $.session.start({ cwd: '/', surface: 'desktop', isInteractive: true })
  expect(told).toEqual(['#080611'])
  const ui = await $.ui.mount({ ...BACKDROP, surface: 'desktop' })
  expect(await ui.find({ type: 'Shader' })).toBeDefined()
  await ui.unmount()

  answers.push({ inside: true, rev: '2', look: look('#aa0000') })
  await round()
  // Nothing new after half a minute: asked again, nothing is set twice.
  answers.push({ inside: true, rev: '2' })
  await round()
  expect(told).toEqual(['#080611', '#aa0000'])
  answers.push({ inside: false, rev: '2' })
  await round()
  expect(told).toEqual(['#080611', '#aa0000', 'clear'])
  answers.push({ inside: true, rev: '3', look: look('#00aa00') })
  await round()
  expect(told).toEqual(['#080611', '#aa0000', 'clear', '#00aa00'])
  expect(asked.map(u => u.split('/').pop())).toEqual(['1', '2', '2', 'off'])
  // IVY Toolbox was closed: the line is dead, and the file says so.
  now = { inside: false, rev: '3', beat: 1_000_000, port: 5000 }
  await round()
  expect(told.at(-1)).toBe('clear')
})
