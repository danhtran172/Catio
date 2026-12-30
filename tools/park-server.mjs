// A stand-in for the server of the park, to try it without the real one: it signs in anybody, keeps `park`, tells whoever
// listens, and holds everyone to the real rules, which it reads from the file they are deployed from.
//
//   node tools/park-server.mjs RULES.json [--port 9123] [--bots 9]     then start Catio with CATIO_PARK=http://127.0.0.1:9123
//   node tools/park-server.mjs RULES.json --check                      only checks the rules
import http from 'node:http'
import { readFileSync } from 'node:fs'

const args = process.argv.slice(2)
const flag = (name, or) => (args.includes(name) ? Number(args[args.indexOf(name) + 1]) : or)
const rules = JSON.parse(readFileSync(args[0], 'utf8')).rules

let tree = {}
let time = null
const now = () => time ?? Date.now()
const split = (path) => path.split('/').filter(Boolean)
const get = (from, keys) => keys.reduce((at, k) => (at && typeof at === 'object' ? at[k] : undefined), from) ?? null
const put = (from, keys, value) => {
  if (!keys.length) return value
  const at = from && typeof from === 'object' ? { ...from } : {}
  const next = put(at[keys[0]], keys.slice(1), value)
  if (next === null || next === undefined) delete at[keys[0]]
  else at[keys[0]] = next
  return Object.keys(at).length ? at : null
}
const stamped = (v, t) => (v && typeof v === 'object' ? (v['.sv'] === 'timestamp' ? t : Object.fromEntries(Object.entries(v).map(([k, w]) => [k, stamped(w, t)]))) : v)

/** What the rules see of a place in the data. */
const snap = (root, keys) => {
  const v = get(root, keys)
  return {
    val: () => v,
    exists: () => v !== null,
    isString: () => typeof v === 'string',
    isNumber: () => typeof v === 'number',
    child: (p) => snap(root, [...keys, ...split(p)]),
    hasChildren: (all) => all.every((k) => get(root, [...keys, k]) !== null),
  }
}
// In the rules a string can be matched against an expression.
Object.defineProperty(String.prototype, 'matches', { value(re) { return re.test(this) }, enumerable: false })
const holds = (rule, before, after, keys, vars, uid, t) => {
  if (typeof rule === 'boolean') return rule
  const names = Object.keys(vars)
  try {
    return !!new Function('auth', 'now', 'root', 'data', 'newData', ...names, `return (${rule})`)(uid ? { uid } : null, t, snap(before, []), snap(before, keys), snap(after, keys), ...names.map((n) => vars[n]))
  } catch {
    return false
  }
}
/** The rules at each step of the way down there. */
function* way(keys) {
  let [at, vars] = [rules, {}]
  yield [at, [], vars]
  for (let i = 0; i < keys.length && at; i++) {
    const wild = Object.keys(at).find((k) => k.startsWith('$'))
    const own = Object.hasOwn(at, keys[i])
    if (!own && wild) vars = { ...vars, [wild]: keys[i] }
    at = own ? at[keys[i]] : wild ? at[wild] : null
    if (at) yield [at, keys.slice(0, i + 1), vars]
  }
}
const may = (kind, before, after, keys, uid, t) => [...way(keys)].some(([r, at, vars]) => r[kind] !== undefined && holds(r[kind], before, after, at, vars, uid, t))
const valid = (before, after, keys, uid, t) => {
  const below = (at) => {
    const v = get(after, at)
    if (v === null) return true
    const ok = [...way(at)].filter(([, k]) => k.length === at.length).every(([r, k, vars]) => r['.validate'] === undefined || holds(r['.validate'], before, after, k, vars, uid, t))
    return ok && (typeof v !== 'object' || Object.keys(v).every((k) => below([...at, k])))
  }
  const above = [...way(keys)].filter(([, k]) => k.length < keys.length && get(after, k) !== null)
  return below(keys) && above.every(([r, k, vars]) => r['.validate'] === undefined || holds(r['.validate'], before, after, k, vars, uid, t))
}

const ears = new Set()
const tell = (event, keys, data) => {
  for (const e of ears) {
    if (!e.keys.every((k, i) => k === keys[i])) continue
    e.res.write(`event: ${event}\ndata: ${JSON.stringify({ path: '/' + keys.slice(e.keys.length).join('/'), data })}\n\n`)
  }
}
/** `false`: the rules do not allow it. */
function write(uid, keys, value, patch) {
  const t = now()
  const v = stamped(value, t)
  const parts = patch ? Object.entries(v).map(([k, w]) => [[...keys, k], w]) : [[keys, v]]
  const after = parts.reduce((all, [k, w]) => put(all, k, w), tree) ?? {}
  if (!parts.every(([k]) => may('.write', tree, after, k, uid, t) && valid(tree, after, k, uid, t))) return false
  tree = after
  tell(patch ? 'patch' : 'put', keys, v)
  return true
}

const SOME = [
  ['Mướp', 'moggy tabby', '3.0 0', '-5 8 6 2'], ['Bông', 'persian white', '2.6 0', '8 -4 5 -3'], ['Mun', 'moggy black', '2.0 0', '1 5 -8 7'], ['Cam', 'moggy orange', '4.0 0', '9 1 6 1'],
  ['Luna', 'siamese seal', '1.6 0', '-3 7 2 8'], ['Tofu', 'british golden', '3.0 0', '4 2 8 -2'], ['Kem', 'ragdoll seal', '2.0 0.2', '3 1 7 0'], ['Đốm', 'moggy calico', '2.0 0', '-6 9 -4 6'], ['Xám', 'british blue', '2.4 0', '6 -5 -7 -4'],
]
const enter = (uid, slot, [name, who, look, nature]) => write(uid, ['park', 'cats', slot], { uid, since: { '.sv': 'timestamp' }, seen: { '.sv': 'timestamp' }, name, who, look, nature })

if (args.includes('--check')) check()
else serve()

function serve() {
  let people = 0
  const hold = { 'content-type': 'application/json' }
  http
    .createServer((req, res) => {
      const url = new URL(req.url, 'http://x')
      let body = ''
      req.on('data', (d) => (body += d))
      req.on('end', () => {
        const say = (code, o) => res.writeHead(code, hold).end(JSON.stringify(o))
        if (url.pathname.endsWith('/accounts:signUp')) {
          const id = `guest${++people}`
          return say(200, { idToken: `t-${id}`, refreshToken: `r-${id}`, localId: id, expiresIn: '3600' })
        }
        if (url.pathname.endsWith('/token')) {
          const id = new URLSearchParams(body).get('refresh_token')?.slice(2)
          return id ? say(200, { id_token: `t-${id}`, refresh_token: `r-${id}`, user_id: id, expires_in: '3600' }) : say(400, {})
        }
        // For trying what happens then: everyone is gone all of a sudden.
        if (url.pathname === '/forget') {
          tree = {}
          tell('put', ['park', 'cats'], null)
          return say(200, null)
        }
        const uid = url.searchParams.get('auth')?.slice(2)
        const keys = split(url.pathname.replace(/\.json$/, ''))
        if (req.method === 'GET') {
          if (!may('.read', tree, tree, keys, uid, now())) return say(401, { error: 'Permission denied' })
          if (!req.headers.accept?.includes('text/event-stream')) return say(200, get(tree, keys))
          res.writeHead(200, { 'content-type': 'text/event-stream' })
          const ear = { res, keys }
          ears.add(ear)
          res.write(`event: put\ndata: ${JSON.stringify({ path: '/', data: get(tree, keys) })}\n\n`)
          const beat = setInterval(() => res.write('event: keep-alive\ndata: null\n\n'), 30000)
          return res.on('close', () => (ears.delete(ear), clearInterval(beat)))
        }
        const value = req.method === 'DELETE' ? null : JSON.parse(body)
        const done = write(uid, keys, value, req.method === 'PATCH')
        console.log(req.method, url.pathname, uid, done ? 'ok' : 'denied')
        return done ? say(200, value) : say(401, { error: 'Permission denied' })
      })
    })
    .listen(flag('--port', 9123), '127.0.0.1', () => console.log('the park is open'))
  const bots = SOME.slice(0, flag('--bots', 0))
  bots.forEach((b, i) => enter(`bot${i}`, 'abcdefghij'[i], b))
  setInterval(() => bots.forEach((_, i) => write(`bot${i}`, ['park', 'cats', 'abcdefghij'[i]], { seen: { '.sv': 'timestamp' } }, true)), 30000)
}

function check() {
  let bad = 0
  const is = (what, got, want) => {
    if (got !== want) bad++
    console.log(got === want ? 'ok  ' : 'BAD ', what)
  }
  const stamp = { '.sv': 'timestamp' }
  const cat = (uid, more = {}) => ({ uid, since: stamp, seen: stamp, name: 'Mướp', who: 'moggy tabby', look: '2.0 0', nature: '1 2 3 4', ...more })
  const at = (slot, ...more) => ['park', 'cats', slot, ...more]
  time = 1_000_000_000
  is('nobody enters without an account', write(undefined, at('a'), cat('an')), false)
  is('one enters', write('an', at('a'), cat('an')), true)
  is('nobody takes a place that is taken', write('binh', at('a'), cat('binh')), false)
  is('nobody enters as somebody else', write('binh', at('b'), cat('an')), false)
  is('ten find a place', [...'bcdefghij'].every((s) => write(`cat-${s}`, at(s), cat(`cat-${s}`))), true)
  is('there is no eleventh place', ['k', 'aa', '0', 'A', ''].some((s) => write('late', at(s), cat('late'))), false)
  is('nobody writes the whole park', write('an', ['park', 'cats'], { a: cat('an') }), false)
  is('nobody else says that it is still there', write('binh', at('a'), { seen: stamp }, true), false)
  time += 30_000
  is('it says that it is still there', write('an', at('a'), { seen: stamp }, true), true)
  is('and it did not come anew', get(tree, at('a', 'since')), 1_000_000_000)
  is('no time but now', write('an', at('a'), { seen: time + 9e9 }, true), false)
  is('no longer name than that', write('an', at('a'), cat('an', { name: 'x'.repeat(25) })), false)
  is('nothing that does not belong there', write('an', at('a'), cat('an', { more: 'x' })), false)
  is('nobody sends another one home', write('binh', at('a'), null), false)
  time += 65_000
  is('whoever is silent for 90 seconds loses the place', write('late', at('b'), cat('late')), true)
  is('and whoever is not keeps it', write('later', at('a'), cat('later')), false)
  is('whoever lost it cannot go on', write('cat-b', at('b'), { seen: stamp }, true), false)
  is('it goes home', write('an', at('a'), null), true)
  is('and cannot say that it is still there', write('an', at('a'), { seen: stamp }, true), false)
  is('everyone with an account can look', may('.read', tree, tree, ['park', 'cats'], 'an', time), true)
  is('and nobody without', may('.read', tree, tree, ['park', 'cats'], undefined, time), false)
  // What was there before still works as it did.
  is('a room of CandyPot can be written', write('an', ['rooms', '12345'], { meta: { sessionId: 's', updatedAt: 1 } }), true)
  is('one with a wrong number cannot', write('an', ['rooms', '1234'], { meta: { sessionId: 's', updatedAt: 1 } }), false)
  is('nothing else is open', write('an', ['other'], 'x'), false)
  console.log(bad ? `${bad} went wrong` : 'all is well')
  process.exit(bad ? 1 : 0)
}
