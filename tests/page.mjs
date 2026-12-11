import { createRequire } from 'node:module'
import { readFileSync, mkdirSync } from 'node:fs'
import { fileURLToPath } from 'node:url'
import assert from 'node:assert/strict'

const { chromium } = createRequire(import.meta.url)('playwright-core')
const root = fileURLToPath(new URL('..', import.meta.url))
const shots = process.env.SHOTS

const NOW = Math.floor(Date.now() / 1000)
const JIRA = 'https://acme.atlassian.net/browse/ACME-12'
const PR = 'https://bitbucket.org/acme/shop-api/pull-requests/142'
const task = (id, o) => ({ id, title: id, key: '', project: '', now: {}, next: {}, waiting: {}, links: [], agents: [], opened: 0, done: 0, created: 1, ...o })
const state = (o = {}) => ({
  type: 'state',
  lang: 'en',
  follows: [],
  agents: {},
  live_agents: [],
  projects: [{ dir: '/w/shop-api', name: 'shop-api' }, { dir: '/w/website', name: 'website' }],
  inbox: [],
  unnamed: 0,
  chromeAt: 0,
  chromeError: '',
  tasks: [
    task('t1', { key: 'ACME-12', title: 'Export the orders', next: { text: 'Get Alex to validate', at: NOW }, now: { text: 'Export works locally', by: 'ACME-12 export', at: NOW }, links: [{ url: JIRA, title: 'ACME-12', seen: 'In review · Robin' }, { url: PR, title: '', seen: 'open' }] }),
    task('t2', { key: 'GLX-7', title: 'Slow search page', waiting: { text: 'Sam', at: NOW - 86400 }, next: { text: 'Agree on the cache' } }),
    task('t3', { title: 'Book the team offsite', next: { text: 'Call the venue' }, links: [{ url: 'javascript:alert(1)', title: 'not a link', seen: '' }] }),
    task('t4', { title: 'Old thing', done: NOW }),
  ],
  live: {
    [JIRA]: { kind: 'jira', status: 'In review', assignee: 'Robin', text: 'In review · Robin', tone: 'info', at: NOW, error: '' },
    [PR]: { kind: 'pr', state: 'OPEN', approvals: 2, reviewers: 2, build: 'ok', text: 'open · 2/2 approvals · build ✓', tone: 'ok', at: NOW, error: '' },
  },
  ...o,
})

function fake({ lang, st }) {
  const listeners = []
  let current = st
  window.squadron_state = st
  window.sent = []
  window.emit = (m) => listeners.forEach((l) => l(m))
  window.squadron = {
    lang,
    on: (l) => listeners.push(l),
    send: (m) => {
      window.sent.push(m)
      if (m.type === 'ready') setTimeout(() => window.emit(current), 10)
      if (m.type === 'move') {
        const open = current.tasks.filter((t) => !t.done)
        const t = open.find((x) => x.id === m.id)
        const rest = open.filter((x) => x !== t)
        rest.splice(m.index, 0, t)
        current = { ...current, tasks: [...rest, ...current.tasks.filter((x) => x.done)] }
        setTimeout(() => window.emit(current), 10)
      }
    },
  }
}

const launch = { headless: true, ...(process.env.CHROME_PATH ? { executablePath: process.env.CHROME_PATH } : {}) }
const browser = await chromium.launch(launch)
const errors = []

async function open(lang, st, width = 1040) {
  const ctx = await browser.newContext({ viewport: { width, height: 1000 }, locale: lang })
  await ctx.route('http://panel.test/**', (route) => {
    const path = new URL(route.request().url()).pathname
    const file = path === '/_squadron/kit.css' ? `${root}tests/kit.css` : `${root}panel${path}`
    route.fulfill({ body: readFileSync(file), contentType: file.endsWith('.css') ? 'text/css' : file.endsWith('.js') ? 'text/javascript' : 'text/html' })
  })
  const page = await ctx.newPage()
  page.on('pageerror', (e) => errors.push(e.message))
  await page.addInitScript(fake, { lang, st: { ...st, lang } })
  await page.goto('http://panel.test/page.html')
  await page.locator('.card').first().waitFor()
  return page
}

const sent = (page, type) => page.evaluate((type) => window.sent.filter((m) => m.type === type), type)
const titles = (page) => page.locator('.card-title, .row .ttl').evaluateAll((els) => els.map((e) => e.value ?? e.textContent))
const drag = (page, from, to, y) => page.locator(`[data-drag="${from}"]`).dragTo(page.locator(`[data-row="${to}"]`), { targetPosition: { x: 40, y } })

try {
  const page = await open('en', state())
  assert.equal((await sent(page, 'ready'))[0].lang, 'en')

  await page.getByPlaceholder('New task: a title, a Jira key or a link…').fill('GLX-7')
  await page.keyboard.press('Enter')
  assert.deepEqual((await sent(page, 'add'))[0], { type: 'add', text: 'GLX-7' })

  assert.deepEqual(await titles(page), ['Export the orders', 'Slow search page', 'Book the team offsite'])
  assert.equal(await page.locator('.rank').allTextContents().then((r) => r.join()), '2,3')
  await page.getByRole('button', { name: 'Done (1)' }).waitFor()
  assert.equal(await page.locator('.donerow').count(), 0, 'done tasks are folded')
  await page.getByRole('button', { name: 'Done (1)' }).click()
  await page.getByRole('button', { name: 'Reopen' }).click()
  assert.deepEqual((await sent(page, 'done'))[0], { type: 'done', id: 't4', done: false })

  assert.match(await page.locator('[data-row="t2"] .sig').textContent(), /Waiting for Sam/)
  assert.match(await page.locator('[data-row="t3"] .sig').textContent(), /Next: Call the venue/)
  assert.equal(await page.locator('[data-row="t2"] .dot').count(), 0)

  assert.equal(await page.locator('.now .card-title').inputValue(), 'Export the orders')
  assert.deepEqual((await sent(page, 'open')).map((m) => m.id), ['t1'])
  assert.match(await page.locator('.now .by.agent').first().textContent(), /^by the agent “ACME-12 export” · today at \d\d:\d\d$/)
  assert.match(await page.locator('.now .by:not(.agent)').first().textContent(), /^you · today at \d\d:\d\d$/)
  assert.equal(await page.locator('.now .by.agent').first().evaluate((e) => getComputedStyle(e).backgroundColor), 'rgba(0, 0, 0, 0)')

  await page.locator('.now textarea[data-field="next"]').fill('Ask Alex again')
  await page.locator('.now textarea[data-field="now"]').focus()
  assert.deepEqual(await sent(page, 'edit'), [{ type: 'edit', id: 't1', field: 'next', text: 'Ask Alex again' }])

  await page.locator('.now select').selectOption('/w/website')
  assert.deepEqual((await sent(page, 'edit')).at(-1), { type: 'edit', id: 't1', field: 'project', text: '/w/website' })

  const a = page.locator('.now .lk a')
  assert.equal(await a.count(), 2)
  assert.equal(await a.first().getAttribute('href'), JIRA)
  assert.equal(await page.locator('.now .lk .dot').count(), 1, 'only the PR changed (approved vs open)')
  assert.deepEqual(await page.locator('.now .lk .st').allTextContents(), ['In review · Robin', 'open · 2/2 approvals · build ✓'])

  assert.equal(await page.locator('.now .card').getAttribute('role'), 'group')
  assert.equal(await page.locator('.now .card').getAttribute('aria-expanded'), null)
  assert.equal(await page.getByRole('group', { name: /Export the orders/ }).count(), 1)
  assert.equal(await page.getByRole('button', { name: /Book the team offsite/, expanded: false }).count(), 1)
  await page.locator('[data-row="t3"]').click()
  assert.equal(await page.locator('.card-under').count(), 1)
  assert.equal(await page.getByRole('button', { name: /Book the team offsite/, expanded: true }).count(), 1)
  for (const name of ['Where I left off', 'Next step', 'Waiting for', 'Paste a link and press Enter', 'Title (optional)', 'Task title', 'New task: a title, a Jira key or a link…']) {
    assert.ok(await page.getByRole('textbox', { name, exact: true }).count(), name)
  }
  assert.deepEqual((await sent(page, 'open')).at(-1), { type: 'open', id: 't3' })
  assert.equal(await page.locator('.card-under a').count(), 0, 'non-https is plain text')
  assert.match(await page.locator('.card-under .lk').textContent(), /not a link/)
  await page.locator('[data-row="t3"]').click()
  assert.equal(await page.locator('.card-under').count(), 0)

  await page.locator('[data-row="t3"]').focus()
  await page.keyboard.press('Alt+ArrowUp')
  assert.deepEqual((await sent(page, 'move')).at(-1), { type: 'move', id: 't3', index: 1 })
  await page.locator('[data-row="t3"] .rank', { hasText: '2' }).waitFor()
  assert.deepEqual(await titles(page), ['Export the orders', 'Book the team offsite', 'Slow search page'])

  await drag(page, 't2', 't1', 4)
  assert.deepEqual((await sent(page, 'move')).at(-1), { type: 'move', id: 't2', index: 0 })
  await page.locator('.now .card-title[data-id="t2"]').waitFor()
  assert.equal((await sent(page, 'open')).filter((m) => m.id === 't2').length, 1, 'open once when a task becomes first')

  await page.getByRole('button', { name: 'Finish' }).click()
  assert.deepEqual((await sent(page, 'done')).at(-1), { type: 'done', id: 't2', done: true })

  const acc = await open('en', state({
    tasks: [task('t1', { links: [{ url: 'https://acme.atlassian.net/browse/ACME-12', title: 'ACME-12', seen: '' }, { url: 'https://x.test/a', title: 'X', seen: '' }, { url: PR, title: 'PR', seen: 'open' }] })],
    live: { 'https://acme.atlassian.net/browse/ACME-12': { text: '', tone: '', at: 0, error: 'no-account' }, 'https://x.test/a': { text: 'old', tone: '', at: 5, error: 'network' }, [PR]: { text: 'open', tone: '', at: 5, error: 'refused', account: 'acc-bb' } },
  }))
  await acc.getByRole('button', { name: 'Connect an account' }).first().click()
  assert.deepEqual((await sent(acc, 'account'))[0], { type: 'account', site: 'acme.atlassian.net', account: '' })
  await acc.getByRole('button', { name: 'Connect an account' }).nth(1).click()
  assert.deepEqual((await sent(acc, 'account'))[1], { type: 'account', site: 'bitbucket.org', account: 'acc-bb' })
  assert.equal(await acc.locator('.lk .st.err').count(), 3)
  const sts = await acc.locator('.lk .st').allTextContents()
  assert.match(sts[1], /^old · Unreachable · state from \d\d\/\d\d at \d\d:\d\d$/)
  assert.equal(sts[0], 'No account for this site')
  const fresh = await open('en', state({ tasks: [task('t1', { links: [{ url: 'https://x.test/a', title: 'X', seen: '' }] })], live: { 'https://x.test/a': { text: 'old', tone: '', at: NOW, error: 'network' } } }))
  assert.match(await fresh.locator('.lk .st').textContent(), /^old · Unreachable · state from today at \d\d:\d\d$/)
  const frold = await open('fr', state({ tasks: [task('t1', { links: [{ url: 'https://x.test/a', title: 'X', seen: '' }] })], live: { 'https://x.test/a': { text: 'old', tone: '', at: 1700000000, error: 'network' } } }))
  assert.match(await frold.locator('.lk .st').textContent(), /^old · Injoignable · état du \d\d\/\d\d à \d\d:\d\d$/)
  await acc.evaluate(() => window.emit({ type: 'error', text: 'Choose a project for this task first.' }))
  await acc.getByText('Choose a project for this task first.').waitFor()

  const sigState = state({
    agents: { t2: [{ id: 'a', name: 'Build agent', status: 'working', waiting: 'permission', archived: false }] },
    live: { 'https://x.test/2': { text: 'merged', tone: 'ok', alert: false, at: 1, error: '' }, 'https://x.test/3': { text: 'failed', tone: 'err', alert: true, at: 1, error: '' } },
    tasks: [
      task('t1', { title: 'first' }),
      task('t2', { title: 'agent', links: [{ url: 'https://x.test/2', title: 'L2', seen: 'open' }], waiting: { text: 'Sam' }, next: { text: 'n2' } }),
      task('t3', { title: 'link', links: [{ url: 'https://x.test/3', title: 'L3', seen: 'open' }], waiting: { text: 'Sam' }, next: { text: 'n3' } }),
      task('t4', { title: 'waits', waiting: { text: 'Sam' }, next: { text: 'n4' } }),
      task('t5', { title: 'next', next: { text: 'n5' } }),
      task('t6', { title: 'today', waiting: { text: 'Sam', at: NOW } }),
      task('t7', { title: 'earlier', waiting: { text: 'Sam', at: Date.UTC(2026, 0, 2, 12) / 1000 } }),
    ],
  })
  const sig = await open('en', sigState)
  const text = (id) => sig.locator(`[data-row="${id}"] .sig`).textContent()
  assert.equal(await text('t2'), 'Build agent · waits for you')
  assert.equal(await sig.locator('[data-row="t2"] .sig .dot').count(), 1)
  assert.equal(await text('t3'), 'L3: failed')
  assert.equal(await sig.locator('[data-row="t3"] .sig .dot').count(), 1)
  assert.equal(await text('t4'), 'Waiting for Sam')
  assert.equal(await text('t5'), 'Next: n5')
  assert.equal(await sig.locator('[data-row="t4"] .dot, [data-row="t5"] .dot').count(), 0)
  assert.match(await text('t6'), /^Waiting for Sam · today at \d\d:\d\d$/)
  assert.equal(await text('t7'), 'Waiting for Sam · since 01/02')
  const frSig = await open('fr', sigState)
  const frText = (id) => frSig.locator(`[data-row="${id}"] .sig`).textContent()
  assert.equal(await frText('t3'), 'L3\u00a0: failed')
  assert.match(await frText('t6'), /^J’attends Sam · aujourd’hui à \d\d:\d\d$/)
  assert.equal(await frText('t7'), 'J’attends Sam · depuis le 02/01')
  assert.equal(await frText('t5'), 'Prochaine\u00a0: n5')

  for (const [lang, want] of [['en', /^by an agent · /], ['fr', /^par un agent · /]]) {
    const nameless = await open(lang, state({ tasks: [task('t1', { now: { text: 'Done', by: '', agent: true, at: NOW } })] }))
    assert.match(await nameless.locator('.now .by').first().textContent(), want)
  }

  const typ = await open('en', state())
  const nx = typ.locator('.now textarea[data-field="next"]')
  await nx.fill('Ask ')
  await typ.evaluate(() => window.emit(window.squadron_state))
  assert.equal(await typ.evaluate(() => [document.activeElement.dataset.k, document.activeElement.value, document.activeElement.selectionStart]).then((a) => a.join('|')), 't1:next|Ask |4')
  await typ.keyboard.type('Alex')
  await typ.locator('.now textarea[data-field="now"]').focus()
  assert.deepEqual(await sent(typ, 'edit'), [{ type: 'edit', id: 't1', field: 'next', text: 'Ask Alex' }])
  const mid = await open('en', state())
  await mid.locator('.now textarea[data-field="next"]').fill('Only before the state')
  await mid.evaluate(() => window.emit(window.squadron_state))
  await mid.locator('.now textarea[data-field="now"]').focus()
  assert.equal((await sent(mid, 'edit')).length, 1, 'text typed before a state message is still saved, once')

  const fast = await open('en', state())
  const first = (o) => fast.evaluate((o) => window.emit({ ...window.squadron_state, tasks: [{ ...window.squadron_state.tasks[0], id: 't9', key: 'GLX-9', links: [], ...o }, ...window.squadron_state.tasks] }), o)
  await first({ title: 'GLX-9' })
  await fast.locator('.now .card-key', { hasText: 'GLX-9' }).waitFor()
  assert.equal((await titles(fast))[0], 'GLX-9', 'the new task shows before Jira answers')
  await first({ title: 'Slow login' })
  assert.equal((await titles(fast))[0], 'Slow login')

  const ttl = await open('en', state())
  const tt = ttl.locator('.now .card-title')
  await tt.click()
  await tt.fill('Export all the orders')
  await ttl.keyboard.press('Enter')
  assert.deepEqual(await sent(ttl, 'edit'), [{ type: 'edit', id: 't1', field: 'title', text: 'Export all the orders' }])
  await tt.fill('Blur saves too')
  await ttl.locator('#q').focus()
  assert.deepEqual((await sent(ttl, 'edit')).at(-1), { type: 'edit', id: 't1', field: 'title', text: 'Blur saves too' })
  await tt.fill('  ')
  await ttl.locator('#q').focus()
  await tt.fill('Not this')
  await ttl.keyboard.press('Escape')
  assert.equal((await sent(ttl, 'edit')).length, 2, 'an empty title or Escape saves nothing')
  assert.equal(await tt.inputValue(), 'Blur saves too')

  const lk = await open('en', state())
  const form = lk.locator('.now .addlink')
  await form.locator('input').first().fill('ftp://nope.test/x')
  await form.locator('button[type=submit]').click()
  assert.equal(await lk.locator('.now .msg').textContent(), 'Only https:// links can be added.')
  assert.equal(await form.locator('input').first().inputValue(), 'ftp://nope.test/x')
  assert.equal((await sent(lk, 'link.add')).length, 0)
  await form.locator('input').first().fill('https://docs.test/api')
  await form.locator('input').nth(1).fill('API docs')
  await form.locator('button[type=submit]').click()
  assert.deepEqual((await sent(lk, 'link.add'))[0], { type: 'link.add', id: 't1', url: 'https://docs.test/api', title: 'API docs' })
  await lk.locator('.now .lk').first().hover()
  await lk.locator('.now [data-act="rename"]').first().click()
  await lk.locator('.now input.rename').fill('Jira ticket')
  await lk.keyboard.press('Enter')
  assert.deepEqual((await sent(lk, 'link.rename')), [{ type: 'link.rename', id: 't1', url: JIRA, title: 'Jira ticket' }])
  await lk.locator('.now [data-act="rename"]').nth(1).click()
  await lk.locator('.now input.rename').fill('PR 142')
  await lk.locator('#q').focus()
  assert.deepEqual((await sent(lk, 'link.rename')).at(-1), { type: 'link.rename', id: 't1', url: PR, title: 'PR 142' })

  const rail = await open('en', state({
    inbox: [{ id: 'g1', name: 'Search refactor', hash: 'h1' }, { id: 'g2', name: 'Holiday plans', hash: 'h2' }],
    unnamed: 2,
    chromeAt: NOW,
    follows: [
      { id: 'f1', client: 'Acme', title: 'Roadmap', url: 'https://acme.test/roadmap' },
      { id: 'f2', client: 'Acme', title: '', url: 'https://acme.test/board' },
      { id: 'f3', client: 'Globex', title: 'Status', url: 'https://globex.test/s' },
      { id: 'f4', client: 'Globex', title: 'Intranet', url: 'http://intranet.globex.test/' },
    ],
  }))
  assert.equal(await rail.locator('.badge').textContent(), '2')
  assert.deepEqual(await rail.locator('.sort-row .nm').allTextContents(), ['Search refactor', 'Holiday plans'])
  assert.match(await rail.locator('#rail').textContent(), /2 unnamed groups ignored: name them in Chrome to import them/)
  assert.match(await rail.locator('#rail').textContent(), /Chrome state at \d\d:\d\d/)
  await rail.getByRole('button', { name: 'Import from Chrome' }).click()
  assert.deepEqual((await sent(rail, 'chrome'))[0], { type: 'chrome' })
  await rail.locator('[data-group="g2"] [data-act="classify"][data-work="0"]').click()
  assert.deepEqual((await sent(rail, 'classify')).at(-1), { type: 'classify', id: 'g2', work: false })
  assert.equal(await rail.getByText('Imported. You can close its tabs in Chrome.').count(), 0, 'no reminder after Private')
  await rail.evaluate(() => window.emit({ type: 'classified', id: 'g2', ok: true, work: false }))
  assert.equal(await rail.getByText('Imported. You can close its tabs in Chrome.').count(), 0, 'no reminder after Private')
  await rail.locator('[data-group="g1"] [data-act="classify"][data-work="1"]').click()
  assert.deepEqual((await sent(rail, 'classify')).at(-1), { type: 'classify', id: 'g1', work: true })
  assert.equal(await rail.getByText('Imported. You can close its tabs in Chrome.').count(), 0, 'no reminder before the import succeeded')
  await rail.evaluate(() => window.emit({ type: 'error', text: 'This group is no longer in Chrome: import from Chrome again.' }))
  await rail.locator('#err', { hasText: 'This group is no longer in Chrome' }).waitFor()
  assert.equal(await rail.getByText('Imported. You can close its tabs in Chrome.').count(), 0, 'no reminder after a failed import')
  await rail.locator('[data-group="g1"] [data-act="classify"][data-work="1"]').click()
  await rail.evaluate(() => window.emit({ type: 'classified', id: 'g1', ok: true, work: true }))
  await rail.getByText('Imported. You can close its tabs in Chrome.').waitFor()
  await rail.evaluate(() => window.emit({ ...window.squadron_state, chromeAt: window.squadron_state.chromeAt + 60 }))
  assert.equal(await rail.getByText('Imported. You can close its tabs in Chrome.').count(), 0, 'a rescan clears the reminder')

  const groups = rail.locator('.client')
  assert.deepEqual(await groups.locator('.up').allTextContents(), ['Acme', 'Globex'])
  assert.equal(await groups.first().locator('a').first().getAttribute('href'), 'https://acme.test/roadmap')
  assert.equal(await groups.first().locator('a').nth(1).textContent(), 'acme.test/board')
  assert.equal(await groups.nth(1).locator('a').count(), 1, 'an http:// follow-up is plain text')
  assert.equal(await groups.nth(1).locator('.fw .plain').textContent(), 'Intranet')
  const acme = groups.first()
  await acme.getByRole('button', { name: 'Add an address to Acme' }).click()
  assert.equal(await acme.locator('form input').first().evaluate((e) => e === document.activeElement), true, 'the address input is focused')
  await acme.locator('form input').first().fill('http://nope.test')
  await rail.keyboard.press('Enter')
  assert.equal(await rail.locator('#rail .msg').textContent(), 'Only https:// links can be added.')
  assert.equal(await acme.locator('form input').first().inputValue(), 'http://nope.test')
  assert.equal((await sent(rail, 'follow.add')).length, 0)
  await acme.locator('form input').first().fill('https://acme.test/new')
  await acme.locator('form input').nth(1).fill('New one')
  await rail.keyboard.press('Enter')
  assert.deepEqual((await sent(rail, 'follow.add'))[0], { type: 'follow.add', client: 'Acme', url: 'https://acme.test/new', title: 'New one' })
  await acme.locator('[data-act="follow-edit"]').first().click()
  await rail.locator('.fedit input').nth(0).fill('Globex')
  await rail.locator('.fedit input').nth(1).fill('Plan')
  assert.equal((await sent(rail, 'follow.edit')).length, 0, 'moving between the two inputs does not save')
  await rail.keyboard.press('Enter')
  assert.deepEqual((await sent(rail, 'follow.edit'))[0], { type: 'follow.edit', id: 'f1', client: 'Globex', title: 'Plan' })
  await groups.nth(1).locator('.fw').first().getByRole('button', { name: 'Remove the follow-up' }).click()
  assert.equal((await sent(rail, 'follow.remove')).length, 0, 'a first click only asks')
  await groups.nth(1).getByRole('button', { name: 'Yes' }).click()
  assert.deepEqual(await sent(rail, 'follow.remove'), [{ type: 'follow.remove', id: 'f3' }])

  const kind = (id) => `[data-act="del"][data-key="${id}"]`
  const withFollows = (o) => open('en', state({ follows: [{ id: 'f1', client: 'Acme', title: 'Roadmap', url: 'https://acme.test/roadmap' }, { id: 'f2', client: 'Globex', title: '', url: 'https://globex.test/s' }], ...o }))
  const cancels = async (p, trigger, still) => {
    await trigger()
    await p.getByRole('button', { name: 'No' }).click()
    assert.equal(await p.getByRole('button', { name: 'Yes' }).count(), 0, 'No restores the button')
    await trigger()
    await p.keyboard.press('Escape')
    assert.equal(await p.getByRole('button', { name: 'Yes' }).count(), 0, 'Escape restores the button')
    await trigger()
    await p.waitForTimeout(4300)
    assert.equal(await p.getByRole('button', { name: 'Yes' }).count(), 0, 'the timeout restores the button')
    await still()
  }

  const dt = await withFollows({ tasks: [task('t1', { title: 'Alpha' }), task('t2', { title: 'Beta', links: [{ url: JIRA, title: 'ACME-12', seen: '' }] }), task('t4', { title: 'Old thing', done: NOW })] })
  const noDelete = async (p, type) => assert.equal((await sent(p, type)).length, 0, `no ${type} sent`)
  await cancels(dt, () => dt.locator('.now ' + kind('t:t1')).click(), () => noDelete(dt, 'delete'))
  await dt.locator('.now ' + kind('t:t1')).click()
  await dt.evaluate(() => window.emit(window.squadron_state))
  assert.equal(await dt.locator('.now .confirm').count(), 1, 'the confirmation survives a state re-render')
  assert.equal(await dt.locator('.now .confirm').textContent(), 'Delete?YesNo')
  await dt.locator('.now').getByRole('button', { name: 'Yes' }).click()
  assert.deepEqual(await sent(dt, 'delete'), [{ type: 'delete', id: 't1' }])
  await dt.getByRole('button', { name: 'Done (1)' }).click()
  await cancels(dt, () => dt.locator('.donerow ' + kind('t:t4')).click(), () => noDelete(dt, 'delete').catch(() => {}))
  await dt.locator('.donerow ' + kind('t:t4')).click()
  await dt.getByRole('button', { name: 'Yes' }).click()
  assert.deepEqual((await sent(dt, 'delete')).at(-1), { type: 'delete', id: 't4' })
  assert.equal((await sent(dt, 'delete')).length, 2)

  const tm = await withFollows({ tasks: [task('t1', { title: 'Alpha' })] })
  await tm.locator('.now ' + kind('t:t1')).click()
  await tm.locator('.now textarea[data-field="next"]').focus()
  await tm.waitForTimeout(4300)
  assert.equal(await tm.locator('.now .confirm').count(), 0)
  assert.equal(await tm.evaluate(() => document.activeElement?.dataset.field), 'next', 'the timeout leaves focus where the user is typing')

  const dl = await withFollows({ tasks: [task('t1', { title: 'Alpha', links: [{ url: JIRA, title: 'ACME-12', seen: '' }] })] })
  await cancels(dl, () => dl.getByRole('button', { name: 'Remove the link' }).click(), () => noDelete(dl, 'link.remove'))
  await dl.getByRole('button', { name: 'Remove the link' }).click()
  await dl.getByRole('button', { name: 'Yes' }).click()
  assert.deepEqual(await sent(dl, 'link.remove'), [{ type: 'link.remove', id: 't1', url: JIRA }])

  const df = await withFollows()
  await cancels(df, () => df.getByRole('button', { name: 'Remove the follow-up' }).first().click(), () => noDelete(df, 'follow.remove'))

  const dc = await withFollows()
  await cancels(dc, () => dc.getByRole('button', { name: 'Delete client Acme' }).click(), () => noDelete(dc, 'client.delete'))
  await dc.getByRole('button', { name: 'Delete client Acme' }).click()
  await dc.getByRole('button', { name: 'Yes' }).click()
  assert.deepEqual(await sent(dc, 'client.delete'), [{ type: 'client.delete', client: 'Acme' }])

  const rn = await withFollows()
  const acme2 = rn.locator('.client').first()
  await rn.getByRole('button', { name: 'Rename client Acme' }).click()
  assert.equal(await acme2.locator('.crename').evaluate((e) => e === document.activeElement), true)
  await rn.evaluate(() => window.emit(window.squadron_state))
  assert.equal(await rn.locator('.crename').count(), 1, 'a re-render keeps the rename open')
  assert.equal((await sent(rn, 'client.rename')).length, 0, 'a re-render never saves')
  await rn.keyboard.press('Escape')
  await rn.getByRole('button', { name: 'Rename client Acme' }).click()
  await rn.locator('.crename').fill('Acme Corp')
  await rn.keyboard.press('Escape')
  assert.equal((await sent(rn, 'client.rename')).length, 0, 'Escape cancels')
  await rn.getByRole('button', { name: 'Rename client Acme' }).click()
  await rn.keyboard.press('Enter')
  assert.equal((await sent(rn, 'client.rename')).length, 0, 'unchanged sends nothing')
  await rn.getByRole('button', { name: 'Rename client Acme' }).click()
  await rn.locator('.crename').fill('   ')
  await rn.locator('#q').focus()
  assert.equal((await sent(rn, 'client.rename')).length, 0, 'empty sends nothing')
  await rn.getByRole('button', { name: 'Rename client Acme' }).click()
  await rn.locator('.crename').fill('Acme Corp')
  await rn.keyboard.press('Enter')
  await rn.getByRole('button', { name: 'Rename client Globex' }).click()
  await rn.locator('.crename').fill('Globex Inc')
  await rn.locator('#q').focus()
  assert.deepEqual(await sent(rn, 'client.rename'), [{ type: 'client.rename', from: 'Acme', to: 'Acme Corp' }, { type: 'client.rename', from: 'Globex', to: 'Globex Inc' }])

  const ad = await withFollows()
  const g = ad.locator('.client').nth(1)
  assert.equal(await ad.locator('.client > button.ghost').count(), 0, 'no full-width Add button left')
  assert.equal(await ad.getByRole('button', { name: 'Add an address to Globex' }).getAttribute('title'), 'Add an address to Globex')
  await ad.getByRole('button', { name: 'Add an address to Globex' }).click()
  await ad.keyboard.press('Escape')
  assert.equal(await ad.locator('.addfollow').count(), 0, 'Escape closes')
  await ad.getByRole('button', { name: 'Add an address to Globex' }).click()
  await g.locator('form input').first().fill('https://globex.test/x')
  await g.getByRole('button', { name: 'Cancel' }).click()
  assert.equal(await ad.locator('.addfollow').count(), 0, 'Cancel closes')
  await ad.getByRole('button', { name: 'Add an address to Globex' }).click()
  await ad.locator('#q').focus()
  assert.equal(await ad.locator('.addfollow').count(), 0, 'an empty blur closes')
  await ad.getByRole('button', { name: 'New client' }).click()
  await ad.getByRole('button', { name: 'Cancel' }).click()
  assert.equal(await ad.locator('.addfollow').count(), 0)
  assert.equal((await sent(ad, 'follow.add')).length, 0)

  const cb = await withFollows()
  assert.equal(await cb.locator('#cancel').isVisible(), false, 'no Cancel on an empty bar')
  await cb.locator('#q').fill('draft')
  await cb.getByRole('button', { name: 'Cancel' }).click()
  assert.equal(await cb.locator('#q').inputValue(), '')
  await cb.locator('#q').fill('draft')
  await cb.keyboard.press('Escape')
  assert.equal(await cb.locator('#q').inputValue(), '')
  const lf = cb.locator('.now .addlink')
  assert.equal(await lf.getByRole('button', { name: 'Cancel' }).isVisible(), false)
  await lf.locator('input').first().fill('https://x.test')
  await lf.getByRole('button', { name: 'Cancel' }).click()
  assert.deepEqual(await lf.locator('input').evaluateAll((e) => e.map((i) => i.value)), ['', ''])
  await lf.locator('input').first().fill('https://x.test')
  await cb.keyboard.press('Escape')
  assert.deepEqual(await lf.locator('input').evaluateAll((e) => e.map((i) => i.value)), ['', ''])
  assert.equal((await sent(cb, 'add')).length + (await sent(cb, 'link.add')).length, 0)

  const bad = await open('en', state({ chromeError: 'no-session' }))
  assert.equal(await bad.locator('.chrome-err').textContent(), 'No Chrome session found in the profile folder (Settings).')
  assert.equal(await bad.locator('.card-title').inputValue(), 'Export the orders')
  await bad.evaluate(() => window.emit({ ...window.squadron_state, chromeError: 'unreadable' }))
  assert.equal(await bad.locator('.chrome-err').textContent(), 'Chrome session unreadable.')
  await bad.evaluate(() => window.emit({ ...window.squadron_state, chromeError: 'no-start' }))
  assert.equal(await bad.locator('.chrome-err').textContent(), 'The script that reads Chrome did not start. It needs Python 3.')
  await bad.evaluate(() => window.emit({ ...window.squadron_state, chromeError: 'disk on fire' }))
  assert.equal(await bad.locator('.chrome-err').textContent(), 'disk on fire')

  const ag = await open('en', state({
    tasks: [task('t1', { title: 'with project', project: '/w/shop-api' }), task('t2', { title: 'no project' })],
    agents: { t1: [{ id: 'a1', name: 'Builder', status: 'working', waiting: null, archived: false }, { id: 'a2', name: 'Asker', status: 'waiting', waiting: 'question', archived: false }, { id: 'a4', name: 'Old', status: 'done', waiting: null, archived: true }] },
    live_agents: [{ id: 'a1', name: 'Builder' }, { id: 'a2', name: 'Asker' }, { id: 'a3', name: 'Spare' }, { id: 'a5', name: '' }],
  }))
  assert.equal(await ag.locator('.now .ag-btn').count(), 3)
  assert.match(await ag.locator('.now .ag-btn.wait').textContent(), /Asker.*waits for an answer/)
  assert.match(await ag.locator('.now .ag-btn').first().textContent(), /Builder.*working/)
  assert.match(await ag.locator('.now .ag-btn').nth(2).textContent(), /archived/)
  await ag.locator('.now .ag-btn').first().click()
  assert.deepEqual((await sent(ag, 'agent.show'))[0], { type: 'agent.show', agent: 'a1' })
  await ag.locator('.now [data-act="agent.unlink"]').first().click()
  assert.deepEqual((await sent(ag, 'agent.unlink'))[0], { type: 'agent.unlink', id: 't1', agent: 'a1' })
  await ag.getByRole('button', { name: 'New agent' }).first().click()
  assert.deepEqual((await sent(ag, 'agent.new'))[0], { type: 'agent.new', id: 't1' })
  await ag.getByRole('button', { name: 'Link an agent ▾' }).first().click()
  assert.deepEqual(await ag.locator('.now .menu button').allTextContents(), ['Spare'])
  await ag.locator('.now .menu button').click()
  assert.deepEqual((await sent(ag, 'agent.link'))[0], { type: 'agent.link', id: 't1', agent: 'a3' })
  await ag.evaluate(() => window.emit({ type: 'error', text: 'Could not open the window' }))
  await ag.locator('.now .agents [role=alert]').getByText('Could not open the window').waitFor()
  await ag.evaluate(() => window.emit(window.squadron_state))
  await ag.locator('.now .agents [role=alert]').getByText('Could not open the window').waitFor()

  await ag.locator('[data-row="t2"]').click()
  await ag.locator('.card-under').getByRole('button', { name: 'New agent' }).click()
  assert.equal((await sent(ag, 'agent.new')).length, 1, 'no project: the picker comes first')
  await ag.locator('.card-under .picker select').selectOption('/w/website')
  await ag.locator('.card-under').getByRole('button', { name: 'Launch' }).click()
  assert.deepEqual((await sent(ag, 'edit')).at(-1), { type: 'edit', id: 't2', field: 'project', text: '/w/website' })
  assert.deepEqual((await sent(ag, 'agent.new')).at(-1), { type: 'agent.new', id: 't2' })

  const fr = await open('fr', state({ inbox: [{ id: 'g1', name: 'X', hash: 'h' }], unnamed: 2, chromeError: 'no-session' }))
  assert.equal(await fr.getAttribute('html', 'lang'), 'fr')
  assert.equal(await fr.locator('#q').getAttribute('placeholder'), 'Nouvelle tâche : titre, clé Jira ou lien…')
  assert.equal((await sent(fr, 'ready'))[0].lang, 'fr')
  assert.match(await fr.locator('#rail').textContent(), /2 groupes sans nom ignorés\u00a0: nommez-les dans Chrome pour les importer/)
  assert.equal(await fr.locator('.chrome-err').textContent(), 'Aucune session Chrome trouvée dans le dossier du profil (Réglages).')
  await fr.getByRole('button', { name: 'Importer depuis Chrome' }).waitFor()
  await fr.getByRole('button', { name: 'Lier un agent ▾' }).waitFor()
  await fr.getByRole('button', { name: 'Terminées (1)' }).waitFor()
  await fr.getByRole('button', { name: 'Terminer', exact: true }).waitFor()
  assert.deepEqual(await fr.locator('.now .lk .st').allTextContents(), ['In review · Robin', 'ouverte · 2/2 approbations · build ✓'])
  assert.match(await fr.locator('.now .by.agent').first().textContent(), /^par l’agent «\u202fACME-12 export\u202f» · aujourd’hui à \d\d:\d\d$/)
  assert.match(await fr.locator('.now .by:not(.agent)').first().textContent(), /^vous · aujourd’hui à \d\d:\d\d$/)

  const PR2 = 'https://bitbucket.org/acme/shop-api/pull-requests/143'
  const PR3 = 'https://bitbucket.org/acme/shop-api/pull-requests/144'
  const P1 = 'https://bitbucket.org/acme/shop-api/pipelines/results/881'
  const P2 = 'https://bitbucket.org/acme/shop-api/pipelines/results/882'
  const states = state({
    tasks: [task('t1', { links: [PR, PR2, PR3, P1, P2].map((url) => ({ url, title: '', seen: '' })) })],
    live: {
      [PR]: { kind: 'pr', state: 'MERGED', text: 'merged', tone: 'ok' },
      [PR2]: { kind: 'pr', state: 'OPEN', approvals: 1, reviewers: 2, build: 'running', text: 'open · 1/2 approvals · build …', tone: 'info' },
      [PR3]: { kind: 'pr', state: 'DECLINED', text: 'declined', tone: 'err' },
      [P1]: { kind: 'pipeline', state: 'FAILED', text: 'FAILED', tone: 'err' },
      [P2]: { kind: 'pipeline', state: 'IN_PROGRESS', text: 'IN_PROGRESS', tone: 'info' },
    },
  })
  for (const [lang, want] of [
    ['en', ['merged', 'open · 1/2 approvals · build …', 'declined', '✗ failed', 'running']],
    ['fr', ['fusionnée', 'ouverte · 1/2 approbations · build …', 'refusée', '✗ échoué', 'en cours']],
  ]) {
    const p = await open(lang, states)
    assert.deepEqual(await p.locator('.now .lk .st').allTextContents(), want)
  }

  if (shots) {
    mkdirSync(shots, { recursive: true })
    for (const [lang, width] of [['en', 1040], ['fr', 1040], ['en', 760], ['fr', 760]]) {
      const p = await open(lang, state({ inbox: [{ id: 'g1', name: 'Search refactor', hash: 'h' }, { id: 'g2', name: 'Holiday plans', hash: 'h' }], unnamed: 2, chromeAt: NOW, follows: [{ id: 'f1', client: 'Acme', title: 'Roadmap', url: 'https://acme.test/r' }, { id: 'f2', client: 'Globex', title: '', url: 'https://globex.test/board' }], agents: { t1: [{ id: 'a', name: 'ACME-12 export', status: 'working', waiting: 'permission', archived: false }, { id: 'b', name: 'Reviewer', status: 'working', waiting: null, archived: false }] } }), width)
      await p.locator('[data-row="t2"]').click()
      await p.locator('[data-act="client-rename"]').first().click()
      await p.locator('.crename').fill(lang === 'fr' ? 'Acme Groupe' : 'Acme Group')
      await p.screenshot({ path: `${shots}/taches-${lang}-${width}.png`, fullPage: true })
      await p.keyboard.press('Escape')
      await p.locator('.now .card-top [data-act="del"]').click()
      await p.screenshot({ path: `${shots}/taches-${lang}-${width}-confirm.png`, fullPage: true })
    }
  }
  assert.deepEqual(errors, [])
  console.log('page: ok')
} finally {
  await browser.close()
}
