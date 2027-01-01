// The server of the gift codes on this computer, to try the program and the page with: `supabase/gift.sql` in a Postgres of its own, behind the
// addresses they ask. Nothing of it is kept. The page is at http://localhost:9321/codes then, and its password is `thu-thoi`.
//
//   npm install --no-save @electric-sql/pglite
//   node tools/gifts.mjs
//   CATIO_GIFTS=http://127.0.0.1:9321 CATIO_HOME=<an empty folder> cargo test the_server_gives -- --ignored
import { PGlite } from '@electric-sql/pglite';
import { pgcrypto } from '@electric-sql/pglite/contrib/pgcrypto';
import { existsSync, readFileSync } from 'node:fs';
import { createServer } from 'node:http';

const sql = readFileSync(process.argv[2] ?? new URL('../supabase/gift.sql', import.meta.url), 'utf8');
const site = process.argv[3] ?? new URL('../site', import.meta.url).pathname.replace(/^\/(\w:)/, '$1');
const db = new PGlite({ extensions: { pgcrypto } });
await db.exec('create schema extensions; create extension pgcrypto with schema extensions; create role anon nologin; create role authenticated nologin; grant usage on schema public to anon, authenticated;');
await db.exec(sql);
await db.exec(`
    select gift.make('bunny', code => 'OPEN2027');
    select gift.make('coins', 50, code => 'FIFTY');
    select gift.make('coins', 5, uses => 1, code => 'TAKEN');
    update gift.codes set used = 1 where code = 'TAKEN';
    select gift.make('coins', 5, ends => now() - interval '1 day', code => 'LASTYEAR');
    select gift.lock('thu-thoi');
    -- From a later version.
    alter table gift.codes drop constraint codes_kind_check;
    select gift.make('hat', code => 'HATS');
`);
createServer(async (q, a) => {
    let body = '';
    for await (const some of q) body += some;
    const say = (status, what) => a.writeHead(status, { 'Content-Type': 'application/json' }).end(JSON.stringify(what));
    const ask = { '/rest/v1/rpc/redeem': ['p_code', 'p_machine', 'p_knows'], '/rest/v1/rpc/gift_enter': ['p_pass'], '/rest/v1/rpc/gift_desk': ['p_key', 'p_do', 'p_with'] }[q.url];
    if (q.method === 'GET' && !q.url.includes('..')) {
        const file = site + (/\.\w+$/.test(q.url) ? q.url : q.url.replace(/\/?$/, '/index.html'));
        const type = { html: 'text/html', css: 'text/css', js: 'text/javascript', webp: 'image/webp', png: 'image/png', woff2: 'font/woff2' }[file.split('.').pop()];
        if (!type || !existsSync(file)) return say(404, {});
        const { headers } = JSON.parse(readFileSync(site + '/vercel.json', 'utf8'));
        const more = headers.filter((h) => new RegExp(`^${h.source}$`).test(q.url)).flatMap((h) => h.headers).filter((h) => h.key !== 'Cache-Control');
        return a.writeHead(200, { 'Content-Type': type, ...Object.fromEntries(more.map((h) => [h.key, h.value])) }).end(readFileSync(file));
    }
    if (q.method !== 'POST' || !ask || !q.headers.apikey) return say(404, {});
    try {
        const given = JSON.parse(body);
        const r = await db.transaction(async (t) => {
            await t.query(`select set_config('request.headers', $1, true)`, [JSON.stringify({ 'x-forwarded-for': '127.0.0.1' })]);
            await t.exec('set local role anon');
            return t.query(`select public.${q.url.split('/').pop()}(${ask.map((n, i) => `${n} => $${i + 1}`)}) as it`, ask.map((n) => given[n]));
        });
        console.log(given.p_code ?? given.p_do ?? 'enter', given.p_do ? r.rows[0].it.is : r.rows[0].it);
        say(200, r.rows[0].it);
    } catch (e) {
        console.log(String(e));
        say(400, { message: String(e) });
    }
}).listen(9321, '127.0.0.1', () => console.log('http://127.0.0.1:9321'));
