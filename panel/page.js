const known = (l) => (l === 'en' || l === 'fr' ? l : null)
const lang = known(squadron.lang) || known(location.hash.slice(1)) || [...(navigator.languages ?? []), navigator.language, 'en'].map((l) => known((l || '').slice(0, 2).toLowerCase())).find(Boolean)
document.documentElement.lang = lang
// squadron.lang only comes after the page loaded: reload once in Squadron's language, kept in the hash so it never loops.
squadron.language?.((l) => {
  if (!known(l) || l === lang) return
  location.hash = l
  location.reload()
})

const T =
  lang === 'fr'
    ? {
        add: 'Nouvelle tâche : titre, clé Jira ou lien…', addBtn: 'Ajouter', now: 'Maintenant', next: 'Ensuite', done: 'Terminées', reopen: 'Rouvrir', finish: 'Terminer', del: 'Supprimer', delQ: 'Supprimer\u00a0?', yes: 'Oui', no: 'Non', cancel: 'Annuler', renameClient: (c) => `Renommer le client ${c}`, addAddr: (c) => `Ajouter une adresse à ${c}`, delClient: (c) => `Supprimer le client ${c}`,
        project: 'Projet', none: 'Aucun', drag: 'Glisser pour réordonner', links: 'Liens', addLink: 'Collez un lien et appuyez sur Entrée', rmLink: 'Retirer le lien',
        notes: { now: ['Où j’en suis', 'Où en est-elle ?'], next: ['Prochaine étape', 'Et ensuite ?'], waiting: ['J’attends', 'Personne'] },
        byAgent: (n) => (n ? `par l’agent « ${n} »` : 'par un agent'), byYou: 'vous', since: 'depuis le', today: (h) => `aujourd’hui à ${h}`, stateToday: (h) => `état d’aujourd’hui à ${h}`, stateOn: (d, h) => `état du ${d} à ${h}`, colon: '\u00a0: ', waits: 'vous attend', waitFor: 'J’attends', nextSig: 'Prochaine :',
        account: 'Connecter un compte', titleOpt: 'Titre (facultatif)', taskTitle: 'Titre de la tâche', rename: 'Renommer le lien', httpsOnly: 'Seuls les liens https:// peuvent être ajoutés.', err: { 'no-account': 'Pas de compte pour ce site', refused: 'Accès refusé', other: 'Injoignable' },
        imp: 'Importer depuis Chrome', sort: 'À classer', sortNone: 'Rien à classer', work: 'Travail', priv: 'Privé', chromeAt: (h) => `État de Chrome à ${h}`,
        unnamed: (n) => `${n} ${n > 1 ? 'groupes sans nom ignorés' : 'groupe sans nom ignoré'}\u00a0: nommez-${n > 1 ? 'les' : 'le'} dans Chrome pour ${n > 1 ? 'les' : 'le'} importer`,
        cerr: { 'no-session': 'Aucune session Chrome trouvée dans le dossier du profil (Réglages).', unreadable: 'Session Chrome illisible.', 'no-start': 'Le script qui lit Chrome n’a pas démarré. Il faut Python 3.' }, imported: 'Importé. Vous pouvez fermer ses onglets dans Chrome.',
        follows: 'Suivis', client: 'Client', newClient: 'Nouveau client', editFollow: 'Modifier le suivi', rmFollow: 'Retirer le suivi', followUrl: 'Adresse https://…',
        agents: 'Agents', newAgent: 'Nouvel agent', linkAgent: 'Lier un agent ▾', noAgent: 'Aucun autre agent', unlink: 'Détacher l’agent', pick: 'Choisir un projet', launch: 'Lancer',
        st: { working: 'travaille', permission: 'attend une permission', question: 'attend une réponse', waiting: 'attend', done: 'à l’arrêt', interrupted: 'à l’arrêt', error: 'erreur', archived: 'archivé' },
        pr: { OPEN: 'ouverte', MERGED: 'fusionnée', DECLINED: 'refusée' }, approvals: (a, n) => `${a}/${n} approbations`,
        pipe: { SUCCESSFUL: '✓ réussi', FAILED: '✗ échoué', ERROR: '✗ en erreur', IN_PROGRESS: 'en cours', RUNNING: 'en cours', PENDING: 'en attente', PAUSED: 'en pause', STOPPED: 'arrêté', EXPIRED: 'expiré' },
      }
    : {
        add: 'New task: a title, a Jira key or a link…', addBtn: 'Add', now: 'Now', next: 'Next', done: 'Done', reopen: 'Reopen', finish: 'Finish', del: 'Delete', delQ: 'Delete?', yes: 'Yes', no: 'No', cancel: 'Cancel', renameClient: (c) => `Rename client ${c}`, addAddr: (c) => `Add an address to ${c}`, delClient: (c) => `Delete client ${c}`,
        project: 'Project', none: 'None', drag: 'Drag to reorder', links: 'Links', addLink: 'Paste a link and press Enter', rmLink: 'Remove the link',
        notes: { now: ['Where I left off', 'Where does it stand?'], next: ['Next step', 'What comes next?'], waiting: ['Waiting for', 'Nobody'] },
        byAgent: (n) => (n ? `by the agent “${n}”` : 'by an agent'), byYou: 'you', since: 'since', today: (h) => `today at ${h}`, stateToday: (h) => `state from today at ${h}`, stateOn: (d, h) => `state from ${d} at ${h}`, colon: ': ', waits: 'waits for you', waitFor: 'Waiting for', nextSig: 'Next:',
        account: 'Connect an account', titleOpt: 'Title (optional)', taskTitle: 'Task title', rename: 'Rename the link', httpsOnly: 'Only https:// links can be added.', err: { 'no-account': 'No account for this site', refused: 'Access refused', other: 'Unreachable' },
        imp: 'Import from Chrome', sort: 'To sort', sortNone: 'Nothing to sort', work: 'Work', priv: 'Private', chromeAt: (h) => `Chrome state at ${h}`,
        unnamed: (n) => `${n} unnamed ${n > 1 ? 'groups' : 'group'} ignored: name ${n > 1 ? 'them' : 'it'} in Chrome to import ${n > 1 ? 'them' : 'it'}`,
        cerr: { 'no-session': 'No Chrome session found in the profile folder (Settings).', unreadable: 'Chrome session unreadable.', 'no-start': 'The script that reads Chrome did not start. It needs Python 3.' }, imported: 'Imported. You can close its tabs in Chrome.',
        follows: 'Follow-ups', client: 'Client', newClient: 'New client', editFollow: 'Edit the follow-up', rmFollow: 'Remove the follow-up', followUrl: 'https://… address',
        agents: 'Agents', newAgent: 'New agent', linkAgent: 'Link an agent ▾', noAgent: 'No other agent', unlink: 'Unlink the agent', pick: 'Choose a project', launch: 'Launch',
        st: { working: 'working', permission: 'waits for a permission', question: 'waits for an answer', waiting: 'waiting', done: 'idle', interrupted: 'idle', error: 'error', archived: 'archived' },
        pr: { OPEN: 'open', MERGED: 'merged', DECLINED: 'declined' }, approvals: (a, n) => `${a}/${n} approvals`,
        pipe: { SUCCESSFUL: '✓ passed', FAILED: '✗ failed', ERROR: '✗ error', IN_PROGRESS: 'running', RUNNING: 'running', PENDING: 'pending', PAUSED: 'paused', STOPPED: 'stopped', EXPIRED: 'expired' },
      }

const $ = (s) => document.querySelector(s)
const list = $('#list')
const rail = $('#rail')
$('#q').placeholder = T.add
$('#q').setAttribute('aria-label', T.add)
$('#add .primary').textContent = T.addBtn
$('#cancel').textContent = T.cancel
const esc = (s) => String(s ?? '').replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c])
const today = (at) => new Date(at * 1000).toDateString() === new Date().toDateString()
const when = (at) => (today(at) ? T.today(hhmm(at)) : new Date(at * 1000).toLocaleDateString(lang, { day: '2-digit', month: '2-digit' }))
const stateFrom = (at) => (today(at) ? T.stateToday(hhmm(at)) : T.stateOn(new Date(at * 1000).toLocaleDateString(lang, { day: '2-digit', month: '2-digit' }), hhmm(at)))
const short = (u) => u.replace(/^https?:\/\//, '').replace(/\/$/, '')

let S = { tasks: [] }
let openId = null
let foldDone = false
let firstId = null
let dragId = null
let renaming = null
let rendering = false
let imported = false
let lastAt = null
let addTo = null
let editFollow = null
let renamingClient = null
let confirmKey = null
let delTimer = 0
let linkMenu = null
let picker = null
let errText = ''
let errFor = null
const hhmm = (at) => new Date(at * 1000).toLocaleTimeString(lang, { hour: '2-digit', minute: '2-digit', hourCycle: 'h23' })
const opened = (id) => squadron.send({ type: 'open', id })

const changed = (l, v) => v && v.text && v.text !== l.seen
const builds = { ok: 'build ✓', failed: 'build ✗', running: 'build …' }
function liveText(v) {
  if (v.kind === 'jira') return [v.status, v.assignee].filter(Boolean).join(' · ')
  if (v.kind === 'pipeline') return T.pipe[v.state] || v.state.toLowerCase().replace(/_/g, ' ')
  if (v.kind !== 'pr') return v.text
  if (v.state === 'MERGED' || v.state === 'DECLINED') return T.pr[v.state]
  return [T.pr.OPEN, v.reviewers ? T.approvals(v.approvals, v.reviewers) : '', builds[v.build] || ''].filter(Boolean).join(' · ')
}
function signal(t) {
  const a = (S.agents[t.id] || []).find((x) => x.waiting && !x.archived)
  if (a) return { hot: true, text: `${a.name} · ${T.waits}` }
  const l = t.links.find((x) => changed(x, S.live[x.url]))
  if (l) return { hot: true, text: `${l.title || short(l.url)}${T.colon}${liveText(S.live[l.url])}` }
  if (t.waiting.text) return { text: `${T.waitFor} ${t.waiting.text}${t.waiting.at ? ` · ${today(t.waiting.at) ? '' : `${T.since} `}${when(t.waiting.at)}` : ''}` }
  if (t.next.text) return { text: `${T.nextSig} ${t.next.text}` }
  return null
}
const sigHTML = (t) => {
  const g = signal(t)
  return g ? `<span class="sig ${g.hot ? 'hot' : ''}">${g.hot ? '<span class="dot"></span>' : ''}${esc(g.text)}</span>` : '<span></span>'
}

const byK = (k) => [...document.querySelectorAll('[data-k]')].find((e) => e.dataset.k === k)
const delBtn = (key, msg, label, cls = 'sm ghost del', text = T.del) =>
  confirmKey === key
    ? `<span class="confirm" role="group" aria-label="${T.delQ}"><span>${T.delQ}</span><button class="sm yes" data-act="del-yes" data-msg="${esc(JSON.stringify(msg))}" data-k="dy:${esc(key)}">${T.yes}</button><button class="sm ghost" data-act="del-no" data-k="dn:${esc(key)}">${T.no}</button></span>`
    : `<button class="${cls}" aria-label="${esc(label)}" ${cls.includes('icon') ? `title="${esc(label)}"` : ''} data-act="del" data-key="${esc(key)}" data-k="d:${esc(key)}">${text}</button>`

function noteHTML(t, f) {
  const n = t[f]
  const by = !n.text ? '' : n.by || n.agent ? `<div class="by agent">${esc(T.byAgent(n.by))} · ${when(n.at)}</div>` : n.at ? `<div class="by">${T.byYou} · ${when(n.at)}</div>` : ''
  return `<div class="up">${T.notes[f][0]}</div><div><textarea class="note" rows="1" aria-label="${T.notes[f][0]}" data-field="${f}" data-id="${t.id}" data-k="${t.id}:${f}" data-orig="${esc(n.text)}" placeholder="${T.notes[f][1]}">${esc(n.text)}</textarea>${by}</div>`
}
function linkHTML(t, l) {
  const v = S.live[l.url]
  const title = esc(l.title || short(l.url))
  const rn = renaming && renaming.id === t.id && renaming.url === l.url
  const name = rn ? `<input class="rename" aria-label="${T.rename}" data-k="rn" data-id="${t.id}" data-url="${esc(l.url)}" value="${esc(l.title)}" placeholder="${esc(short(l.url))}" />` : l.url.startsWith('https://') ? `<a href="${esc(l.url)}" target="_blank" rel="noopener">${title}</a>` : `<span class="plain">${title}</span>`
  const msg = v?.error ? T.err[v.error] || T.err.other : ''
  const cls = v?.error || v?.tone === 'err' ? 'err' : v?.tone === 'ok' ? 'ok' : ''
  const text = v && (v.text || msg) ? `<span class="st ${cls}">${changed(l, v) ? '<span class="dot"></span>' : ''}${esc([v.text && liveText(v), msg, v.error && v.text && v.at && stateFrom(v.at)].filter(Boolean).join(' · '))}</span>` : ''
  const fix = v?.error === 'no-account' || v?.error === 'refused' ? `<button class="sm ghost" data-act="account" data-url="${esc(l.url)}">${T.account}</button>` : ''
  return `<div class="lk">${name}<span class="lk-wrap">${text}${fix}<button class="icon rm" aria-label="${T.rename}" data-act="rename" data-id="${t.id}" data-url="${esc(l.url)}">✎</button>${delBtn(`l:${t.id}:${l.url}`, { type: 'link.remove', id: t.id, url: l.url }, T.rmLink, 'icon rm del', '×')}</span></div>`
}
function cardBody(t) {
  return `<div class="cols">
    <div class="notes">${['now', 'next', 'waiting'].map((f) => noteHTML(t, f)).join('')}</div>
    <div><div class="sub"><span class="up">${T.links}</span></div>${t.links.map((l) => linkHTML(t, l)).join('')}
      <form class="addlink" data-id="${t.id}"><input data-k="l:${t.id}" aria-label="${T.addLink}" placeholder="${T.addLink}" /><input class="ltitle" data-k="lt:${t.id}" aria-label="${T.titleOpt}" placeholder="${T.titleOpt}" /><span class="fbtns"><button class="sm" type="submit">${T.addBtn}</button><button class="sm ghost cancel" type="button" data-act="link-cancel">${T.cancel}</button></span></form><div class="msg" role="alert"></div>${agentsHTML(t)}</div></div>`
}
const stateOf = (a) => (a.archived ? 'archived' : a.waiting || a.status)
function agentsHTML(t) {
  const mine = S.agents[t.id] || []
  const rows = mine.map((a) => `<span class="ag"><button class="ag-btn ${a.waiting && !a.archived ? 'wait' : ''}" data-act="agent.show" data-agent="${esc(a.id)}"><span class="ring ${a.archived ? 'archived' : a.waiting ? 'waiting' : esc(a.status)}"></span>${esc(a.name)}<span class="ast">${esc(T.st[stateOf(a)] || stateOf(a))}</span></button><button class="icon rm" aria-label="${T.unlink}" data-act="agent.unlink" data-id="${t.id}" data-agent="${esc(a.id)}">×</button></span>`).join('')
  const free = S.live_agents.filter((a) => a.name && !mine.some((m) => m.id === a.id))
  const menu = linkMenu === t.id ? `<div class="menu">${free.map((a) => `<button data-act="agent.link" data-id="${t.id}" data-agent="${esc(a.id)}">${esc(a.name)}</button>`).join('') || `<span class="muted">${T.noAgent}</span>`}</div>` : ''
  const pick = picker === t.id ? `<div class="picker"><select data-k="pk:${t.id}" aria-label="${T.pick}"><option value="">${T.pick}</option>${S.projects.map((p) => `<option value="${esc(p.dir)}">${esc(p.name)}</option>`).join('')}</select><button class="sm" data-act="launch" data-id="${t.id}">${T.launch}</button></div>` : ''
  const err = errText && errFor === t.id ? `<div class="msg" role="alert">${esc(errText)}</div>` : ''
  return `<div class="agents"><div class="sub"><span class="up">${T.agents}</span></div><div class="ag-list">${rows}</div><div class="agbtns"><button class="sm" data-act="agent.new" data-id="${t.id}">${T.newAgent}</button><span class="menu-wrap"><button class="sm ghost" data-act="linkmenu" data-id="${t.id}">${T.linkAgent}</button>${menu}</span></div>${pick}${err}</div>`
}

function railHTML(s) {
  const err = s.chromeError ? `<div class="chrome-err">${esc(T.cerr[s.chromeError] || s.chromeError)}</div>` : ''
  const sort = s.inbox.map((g) => `<div class="sort-row" data-group="${esc(g.id)}"><span class="nm">${esc(g.name)}</span><button class="sm" data-act="classify" data-work="1" data-gid="${esc(g.id)}">${T.work}</button><button class="sm ghost" data-act="classify" data-work="0" data-gid="${esc(g.id)}">${T.priv}</button></div>`).join('')
  const clients = [...new Set(s.follows.map((f) => f.client))]
  const form = (c) => `<form class="addfollow" data-client="${esc(c ?? '')}">${c === '' ? `<input data-k="fc" aria-label="${T.client}" placeholder="${T.client}" />` : ''}<input data-k="fu:${esc(c)}" aria-label="${T.followUrl}" placeholder="${T.followUrl}" /><input data-k="ft:${esc(c)}" aria-label="${T.titleOpt}" placeholder="${T.titleOpt}" /><span class="fbtns"><button class="sm" type="submit">${T.addBtn}</button><button class="sm ghost" type="button" data-act="follow-cancel">${T.cancel}</button></span></form><div class="msg" role="alert"></div>`
  const row = (f) =>
    editFollow === f.id
      ? `<div class="fedit" data-id="${f.id}"><input data-k="fe:c" aria-label="${T.client}" value="${esc(f.client)}" placeholder="${T.client}" /><input data-k="fe:t" aria-label="${T.titleOpt}" value="${esc(f.title)}" placeholder="${esc(short(f.url))}" /></div>`
      : `<div class="fw">${f.url.startsWith('https://') ? `<a href="${esc(f.url)}" target="_blank" rel="noopener">${esc(f.title || short(f.url))}</a>` : `<span class="plain">${esc(f.title || short(f.url))}</span>`}<button class="icon rm" aria-label="${T.editFollow}" data-act="follow-edit" data-id="${f.id}">✎</button>${delBtn(`f:${f.id}`, { type: 'follow.remove', id: f.id }, T.rmFollow, 'icon rm del', '×')}</div>`
  const head = (c) => `<div class="chead">${renamingClient === c ? `<input class="crename" aria-label="${esc(T.renameClient(c))}" data-k="cr:${esc(c)}" value="${esc(c)}" />` : `<div class="up">${esc(c)}</div>`}<button class="icon rm" aria-label="${esc(T.renameClient(c))}" title="${esc(T.renameClient(c))}" data-act="client-rename" data-client="${esc(c)}">✎</button><button class="icon rm" aria-label="${esc(T.addAddr(c))}" title="${esc(T.addAddr(c))}" data-act="follow-add" data-client="${esc(c)}">+</button>${delBtn(`c:${c}`, { type: 'client.delete', client: c }, T.delClient(c), 'icon rm del', '🗑')}</div>`
  const fl = clients.map((c) => `<div class="client">${head(c)}${s.follows.filter((f) => f.client === c).map(row).join('')}${addTo === c ? form(c) : ''}</div>`).join('')
  const nw = addTo === '' ? `<div class="client">${form('')}</div>` : `<button class="sm ghost" data-act="follow-add" data-client="">${T.newClient}</button>`
  return `<section class="panel"><button class="sm" data-act="chrome">${T.imp}</button>${s.chromeAt ? `<div class="by">${T.chromeAt(hhmm(s.chromeAt))}</div>` : ''}${err}</section>
    <section class="panel"><div class="up">${T.sort}${s.inbox.length ? ` <span class="badge">${s.inbox.length}</span>` : ''}</div>${sort || `<div class="muted">${T.sortNone}</div>`}${s.unnamed ? `<div class="by">${T.unnamed(s.unnamed)}</div>` : ''}${imported ? `<div class="by">${T.imported}</div>` : ''}</section>
    <section class="panel"><div class="up">${T.follows}</div>${fl}${nw}</section>`
}
function projectHTML(t) {
  const opts = S.projects.map((p) => `<option value="${esc(p.dir)}" ${p.dir === t.project ? 'selected' : ''}>${esc(p.name)}</option>`)
  if (t.project && !S.projects.some((p) => p.dir === t.project)) opts.push(`<option value="${esc(t.project)}" selected>${esc(t.project.split('/').pop())}</option>`)
  return `<label class="proj">${T.project} <select data-field="project" data-id="${t.id}" data-k="${t.id}:project"><option value="">${T.none}</option>${opts.join('')}</select></label>`
}
const finishBtn = (t) => `<button class="sm" data-act="done" data-id="${t.id}">${T.finish}</button>${delBtn(`t:${t.id}`, { type: 'delete', id: t.id }, T.del)}`
const handle = (id) => `<span class="handle" draggable="true" data-drag="${id}" title="${T.drag}" aria-hidden="true">⠿</span>`

function render(s) {
  S = s
  if (s.chromeAt !== lastAt) imported = false
  lastAt = s.chromeAt
  const active = document.activeElement?.closest?.('#list, #rail') ? document.activeElement : null
  const keep = active && { k: active.dataset.k, v: active.value, orig: active.dataset.orig, from: active.selectionStart, to: active.selectionEnd }
  const open = s.tasks.filter((t) => !t.done)
  const done = s.tasks.filter((t) => t.done)
  const [first, ...rest] = open
  if (first && first.id !== firstId) opened(first.id)
  firstId = first?.id ?? null
  const now = first ? `<div class="now"><div class="lbl up">${T.now}</div><div class="card" tabindex="0" role="group" aria-label="${esc(first.title)}" data-row="${first.id}" data-k="r:${first.id}"><div class="card-top">${handle(first.id)}<span class="card-key">${esc(first.key)}</span><input class="card-title" aria-label="${T.taskTitle}" data-field="title" data-id="${first.id}" data-k="${first.id}:title" data-orig="${esc(first.title)}" value="${esc(first.title)}" />${projectHTML(first)}${finishBtn(first)}</div>${cardBody(first)}</div></div>` : ''
  const next = rest.map((t, i) => `<div class="row ${openId === t.id ? 'on' : ''}" tabindex="0" role="button" aria-expanded="${openId === t.id}" data-row="${t.id}" data-k="r:${t.id}" data-act="row" data-id="${t.id}">${handle(t.id)}<span class="rank">${i + 2}</span><span class="key">${esc(t.key)}</span><span class="ttl">${esc(t.title)}</span>${sigHTML(t)}</div>${openId === t.id ? `<div class="card card-under"><div class="card-top">${projectHTML(t)}<span class="sp"></span>${finishBtn(t)}</div>${cardBody(t)}</div>` : ''}`).join('')
  const fold = done.length ? `<button class="fold" data-act="fold">${foldDone ? '▾' : '▸'} ${T.done} (${done.length})</button>${foldDone ? done.map((t) => `<div class="donerow"><span class="key">${esc(t.key)}</span><span class="ttl">${esc(t.title)}</span><span class="by">${when(t.done)}</span><span class="acts"><button class="sm ghost" data-act="reopen" data-id="${t.id}">${T.reopen}</button>${delBtn(`t:${t.id}`, { type: 'delete', id: t.id }, T.del)}</span></div>`).join('') : ''}` : ''
  rendering = true
  list.innerHTML = `${now}${rest.length ? `<div class="lbl up">${T.next}</div>` : ''}${next}${fold}`
  rail.innerHTML = railHTML(s)
  $('#err').textContent = errText && !list.querySelector('.agents [role=alert]') ? errText : ''
  rendering = false
  list.querySelectorAll('textarea.note').forEach(grow)
  if (keep) {
    const el = [...document.querySelectorAll('#list [data-k], #rail [data-k]')].find((e) => e.dataset.k === keep.k)
    if (el) {
      el.focus()
      if (keep.v !== undefined && el.matches('textarea, input')) {
        el.value = keep.v
        if (keep.orig !== undefined) el.dataset.orig = keep.orig
        el.setSelectionRange(keep.from, keep.to)
        grow(el)
      }
    }
  }
}
const grow = (t) => {
  if (t.tagName !== 'TEXTAREA') return
  t.style.height = 'auto'
  t.style.height = t.scrollHeight + 'px'
}

const send = (m) => {
  errText = ''
  squadron.send(m)
}
const cancelDel = (force = true) => {
  clearTimeout(delTimer)
  const a = document.activeElement
  const move = force || !a || a === document.body || a.closest('.confirm')
  const key = confirmKey
  confirmKey = null
  render(S)
  if (key && move) byK(`d:${key}`)?.focus()
}
const onClick = (e) => {
  const b = e.target.closest('[data-act]')
  if (!b || e.target.closest('a')) return
  const { act, id, url, agent } = b.dataset
  if (act === 'row') {
    openId = openId === id ? null : id
    if (openId) opened(id)
    render(S)
  } else if (act === 'fold') {
    foldDone = !foldDone
    render(S)
  } else if (act === 'done' || act === 'reopen') send({ type: 'done', id, done: act === 'done' })
  else if (act === 'rename') {
    renaming = { id, url }
    render(S)
    list.querySelector('.rename').select()
  }
  else if (act === 'account') send({ type: 'account', site: new URL(url).host, account: S.live[url]?.account || '' })
  else if (act === 'chrome') send({ type: 'chrome' })
  else if (act === 'classify') {
    errFor = null
    send({ type: 'classify', id: b.dataset.gid, work: b.dataset.work === '1' })
  } else if (act === 'del') {
    confirmKey = b.dataset.key
    clearTimeout(delTimer)
    delTimer = setTimeout(() => cancelDel(false), 4000)
    render(S)
    byK(`dn:${b.dataset.key}`)?.focus()
  } else if (act === 'del-no') cancelDel()
  else if (act === 'del-yes') {
    clearTimeout(delTimer)
    confirmKey = null
    send(JSON.parse(b.dataset.msg))
    render(S)
  } else if (act === 'link-cancel') {
    const form = b.closest('form')
    form.querySelectorAll('input').forEach((i) => (i.value = ''))
    form.nextElementSibling.textContent = ''
    document.activeElement?.blur?.()
  } else if (act === 'follow-cancel') {
    addTo = null
    render(S)
  } else if (act === 'client-rename') {
    renamingClient = b.dataset.client
    render(S)
    rail.querySelector('.crename').select()
  } else if (act === 'follow-add') {
    addTo = b.dataset.client
    render(S)
    rail.querySelector('.addfollow input').focus()
  } else if (act === 'follow-edit') {
    editFollow = id
    render(S)
    rail.querySelector('.fedit input').select()
  } else if (act === 'agent.show') send({ type: 'agent.show', agent })
  else if (act === 'agent.unlink') send({ type: 'agent.unlink', id, agent })
  else if (act === 'agent.link') {
    linkMenu = null
    send({ type: 'agent.link', id, agent })
    render(S)
  } else if (act === 'linkmenu') {
    linkMenu = linkMenu === id ? null : id
    render(S)
  } else if (act === 'agent.new') {
    errFor = id
    if (S.tasks.find((t) => t.id === id)?.project) send({ type: 'agent.new', id })
    else {
      picker = id
      render(S)
    }
  } else if (act === 'launch') {
    const project = b.closest('.picker').querySelector('select').value
    if (!project) return
    errFor = id
    picker = null
    send({ type: 'edit', id, field: 'project', text: project })
    send({ type: 'agent.new', id })
    render(S)
  }
}
list.addEventListener('click', onClick)
rail.addEventListener('click', onClick)
list.addEventListener('change', (e) => {
  const { field, id } = e.target.dataset
  if (field === 'project') send({ type: 'edit', id, field, text: e.target.value })
})
const commitRename = (el) => {
  const r = renaming
  renaming = null
  if (r) send({ type: 'link.rename', id: r.id, url: r.url, title: el.value.trim() })
  render(S)
}
list.addEventListener('focusout', (e) => {
  if (rendering) return
  const el = e.target
  if (el.classList.contains('rename')) commitRename(el)
  else if (el.dataset.field === 'title' && !el.value.trim()) el.value = el.dataset.orig
  else if (el.dataset.orig !== undefined && el.value !== el.dataset.orig) {
    el.dataset.orig = el.value
    send({ type: 'edit', id: el.dataset.id, field: el.dataset.field, text: el.value })
  }
})
list.addEventListener('input', (e) => grow(e.target))
list.addEventListener('submit', (e) => {
  e.preventDefault()
  const [input, title] = e.target.querySelectorAll('input')
  const url = input.value.trim()
  const msg = e.target.nextElementSibling
  msg.textContent = ''
  if (!url) return
  if (!url.startsWith('https://')) {
    msg.textContent = T.httpsOnly
    return
  }
  send({ type: 'link.add', id: e.target.dataset.id, url, title: title.value.trim() })
  input.value = ''
  title.value = ''
})
rail.addEventListener('submit', (e) => {
  e.preventDefault()
  const inputs = [...e.target.querySelectorAll('input')]
  const [url, title] = inputs.slice(-2)
  const client = e.target.dataset.client || inputs[0].value.trim()
  const msg = e.target.nextElementSibling
  msg.textContent = ''
  if (!url.value.trim() || !client) return
  if (!url.value.trim().startsWith('https://')) {
    msg.textContent = T.httpsOnly
    return
  }
  addTo = null
  send({ type: 'follow.add', client, url: url.value.trim(), title: title.value.trim() })
  render(S)
})
const commitFollow = (box) => {
  editFollow = null
  const [client, title] = box.querySelectorAll('input')
  send({ type: 'follow.edit', id: box.dataset.id, client: client.value.trim(), title: title.value.trim() })
  render(S)
}
const commitClient = (el) => {
  const from = renamingClient
  renamingClient = null
  const to = el.value.trim()
  if (from !== null && to && to !== from) send({ type: 'client.rename', from, to })
  render(S)
}
document.addEventListener('keydown', (e) => {
  if (e.key === 'Escape' && confirmKey) cancelDel()
})
rail.addEventListener('keydown', (e) => {
  if (e.target.classList.contains('crename')) {
    if (e.key === 'Enter') commitClient(e.target)
    else if (e.key === 'Escape') {
      renamingClient = null
      render(S)
    }
    return
  }
  if (e.key === 'Escape' && e.target.closest('.addfollow')) {
    addTo = null
    render(S)
    return
  }
  const box = e.target.closest('.fedit')
  if (!box) return
  if (e.key === 'Enter') commitFollow(box)
  else if (e.key === 'Escape') {
    editFollow = null
    render(S)
  }
})
rail.addEventListener('focusout', (e) => {
  if (rendering) return
  if (e.target.classList.contains('crename')) return commitClient(e.target)
  const form = e.target.closest('.addfollow')
  if (form && !form.contains(e.relatedTarget) && !e.relatedTarget?.closest('[data-act]') && [...form.querySelectorAll('input')].every((i) => !i.value.trim())) {
    addTo = null
    render(S)
    return
  }
  const box = e.target.closest('.fedit')
  if (!rendering && box && !box.contains(e.relatedTarget)) commitFollow(box)
})
$('#add').addEventListener('submit', (e) => {
  e.preventDefault()
  const text = $('#q').value.trim()
  if (text) send({ type: 'add', text })
  $('#q').value = ''
})

const openIds = () => S.tasks.filter((t) => !t.done).map((t) => t.id)
$('#q').addEventListener('keydown', (e) => {
  if (e.key === 'Escape') $('#q').value = ''
})
$('#cancel').addEventListener('click', () => {
  $('#q').value = ''
  $('#q').focus()
})
list.addEventListener('keydown', (e) => {
  if (e.key === 'Escape' && e.target.closest('.addlink')) {
    e.target.closest('.addlink').querySelectorAll('input').forEach((i) => (i.value = ''))
    e.target.blur()
    return
  }
  if (e.target.classList.contains('rename')) {
    if (e.key === 'Enter') commitRename(e.target)
    else if (e.key === 'Escape') {
      renaming = null
      render(S)
    }
    return
  }
  if (e.target.dataset.field === 'title') {
    if (e.key === 'Escape') e.target.value = e.target.dataset.orig
    if (e.key === 'Enter' || e.key === 'Escape') e.target.blur()
    return
  }
  const row = e.target.closest('[data-row]')
  if (!row || e.target !== row) return
  const ids = openIds()
  const i = ids.indexOf(row.dataset.row)
  if (e.altKey && (e.key === 'ArrowUp' || e.key === 'ArrowDown')) {
    e.preventDefault()
    const to = Math.max(0, Math.min(ids.length - 1, i + (e.key === 'ArrowUp' ? -1 : 1)))
    if (to !== i) send({ type: 'move', id: ids[i], index: to })
  } else if ((e.key === 'Enter' || e.key === ' ') && row.dataset.act) {
    e.preventDefault()
    row.click()
  }
})

const after = (e) => {
  const r = e.currentTarget.getBoundingClientRect()
  return e.clientY > r.top + r.height / 2
}
const clear = () => list.querySelectorAll('.drop-before, .drop-after').forEach((x) => x.classList.remove('drop-before', 'drop-after'))
list.addEventListener('dragstart', (e) => {
  dragId = e.target.dataset?.drag ?? null
  if (dragId) e.dataTransfer.setData('text/plain', dragId)
})
list.addEventListener('dragend', () => {
  dragId = null
  clear()
})
list.addEventListener('dragover', (e) => {
  const row = e.target.closest('[data-row]')
  if (!dragId || !row) return
  e.preventDefault()
  clear()
  row.classList.add(after({ currentTarget: row, clientY: e.clientY }) ? 'drop-after' : 'drop-before')
})
list.addEventListener('drop', (e) => {
  const row = e.target.closest('[data-row]')
  if (!dragId || !row || row.dataset.row === dragId) return
  e.preventDefault()
  const ids = openIds().filter((id) => id !== dragId)
  const index = ids.indexOf(row.dataset.row) + (after({ currentTarget: row, clientY: e.clientY }) ? 1 : 0)
  clear()
  send({ type: 'move', id: dragId, index })
  dragId = null
})

squadron.on((m) => {
  if (m.type === 'state') render(m)
  else if (m.type === 'classified' && m.ok && m.work) {
    imported = true
    render(S)
  } else if (m.type === 'error') {
    errText = m.text
    render(S)
  }
})
squadron.send({ type: 'ready', lang })
