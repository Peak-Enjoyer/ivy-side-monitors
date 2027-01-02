// Claude wears the theme and the liquid glass of IVY Toolbox, only while it lies in the window of that program.
// IVY Toolbox prepares the whole look and writes it into a file, so a chat has nothing to work out when it opens. After that
// the chat waits on a line to IVY Toolbox, on this PC only, and is told the moment something changes. This reads nothing of
// the conversation and sends nothing of it.
import type { EngineInterface, Register, ThemeSetArgs } from 'claude-code'

type Water = { x: number; y: number; w: number; h: number; ratio: number; flow: number; day: number }
// `args` goes to Claude as it is. Water and landscape come with liquid glass alone.
type Look = { args: ThemeSetArgs; water?: Water; svg?: string }
type State = { inside: boolean; rev: string; look?: Look }
type Now = { inside: boolean; rev: string; beat: number; port?: number }

const SCENE = 'ivy-water'
// Without the line, a file says every ten seconds that IVY Toolbox is still there. Silent for longer, it has crashed.
const SILENT = 35_000

let folder = ''
let worn = ''
// A look that could not be put on is not tried again and again.
let refused = ''
let look: Look | undefined
let following = false

const wear = async ($: EngineInterface, state: State) => {
  if (!state.inside) {
    if (worn !== '') {
      worn = ''
      look = undefined
      await $.theme.clear()
    }
    refused = ''
    return
  }
  if (state.look === undefined || worn === state.rev || refused === state.rev) {
    return
  }
  // The water asks for the new landscape as soon as the theme stands.
  look = state.look
  refused = state.rev
  const { style, ...plain } = look.args
  try {
    await $.theme.set(look.args)
  } catch (error) {
    if (style === undefined) {
      throw error
    }
    await $.theme.set(plain)
  }
  worn = state.rev
  refused = ''
  $.ui.invalidate('ui.render')
}

const files = async ($: EngineInterface, withLook: boolean) => {
  // Both at once: a chat that opens shall not wait.
  const [now, text] = await Promise.all([$.fs.read(`${folder}/now.json`), withLook ? $.fs.read(`${folder}/look.json`).catch(() => '') : ''])
  const said: Now = JSON.parse(now)
  const inside = said.inside && (await $.clock.now()) - said.beat < SILENT
  return { port: said.port, inside, rev: said.rev, text }
}

// One round on the line: it ends when something changed, or after half a minute.
const follow = async ($: EngineInterface) => {
  let pause = 1000
  try {
    const now = await files($, false)
    const have = refused || worn || 'off'
    const answer = now.port ? await $.http.fetch(`http://127.0.0.1:${now.port}/wait/${have}`, { timeoutMs: 45_000 }).catch(() => undefined) : undefined
    if (answer?.ok) {
      await wear($, JSON.parse(answer.text))
      pause = 1
    } else {
      // No line: then the files say how it is.
      const all = await files($, now.rev !== have)
      await wear($, { inside: all.inside, rev: all.rev, look: all.text === '' ? undefined : JSON.parse(all.text) })
      pause = all.inside ? 300 : 1000
    }
  } catch (error) {
    $.ui.log(`ivy-look: ${String(error)}`)
  }
  $.clock.after(pause, () => follow($))
}

export const register: Register = on => {
  on('session.start', async ($, e, next) => {
    try {
      folder = JSON.parse(await $.fs.read(`${$.plugin.root}/where.json`)).folder
      const all = await files($, true)
      await wear($, { inside: all.inside, rev: all.rev, look: all.text === '' ? undefined : JSON.parse(all.text) })
    } catch {
      // IVY Toolbox was never here, or its file is just being written. The line brings the look then.
    }
    if (!following && folder !== '') {
      following = true
      $.clock.after(1, () => follow($))
    }
    return next(e)
  })

  on('ui.render', { component: 'Backdrop' }, ($, e, next) => {
    if ((e.surface !== 'desktop' && e.surface !== 'mobile') || e.props.scene !== SCENE || look?.svg === undefined || look.water === undefined) {
      return next(e)
    }
    const { Shader, Svg } = $.ui.resolve(e)
    return (
      <Shader module="./water.ts" values={look.water}>
        <Svg source={look.svg} alt="The landscape of the theme, under moving water" />
      </Shader>
    )
  })
}
