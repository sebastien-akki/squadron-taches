use crate::model::{Data, link_add};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use squadron_extension_api::{Account, Request, host};
use std::collections::BTreeSet;

const BITBUCKET: &str = "api.bitbucket.org";

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct Live {
    pub kind: String,
    pub state: String,
    pub status: String,
    pub assignee: String,
    pub approvals: u32,
    pub reviewers: u32,
    pub build: String,
    pub text: String,
    pub tone: String,
    pub at: u64,
    pub error: String,
    pub account: String,
}

pub enum Kind {
    Jira { site: String, key: String },
    Pr { ws: String, repo: String, id: u64 },
    Pipeline { ws: String, repo: String, id: u64 },
    Other,
}

type Got = Result<(u16, Value), String>;

pub fn fr() -> bool {
    !cfg!(test) && host::state_get("lang").as_deref() == Some("fr")
}

pub fn kind(url: &str) -> Kind {
    let Some((site, path)) = url.strip_prefix("https://").and_then(|r| r.split_once('/')) else { return Kind::Other };
    let segs: Vec<&str> = path.split(['?', '#']).next().unwrap_or_default().split('/').collect();
    let num = |s: &str| s.parse().ok();
    if site == "bitbucket.org" {
        let (ws, repo) = (segs.first().copied().unwrap_or_default().to_string(), segs.get(1).copied().unwrap_or_default().to_string());
        return match segs.get(2..).unwrap_or_default() {
            ["pull-requests", n, ..] => num(n).map_or(Kind::Other, |id| Kind::Pr { ws, repo, id }),
            ["pipelines", "results", n, ..] => num(n).map_or(Kind::Other, |id| Kind::Pipeline { ws, repo, id }),
            _ => Kind::Other,
        };
    }
    let key = match (segs.first(), segs.get(1), url.split_once("selectedIssue=")) {
        (Some(&"browse"), Some(k), _) => Some(*k),
        (_, _, Some((_, rest))) => rest.split(['&', '#']).next(),
        _ => None,
    };
    match key.and_then(|k| crate::model::jira_key(k).filter(|j| j == k)) {
        Some(key) => Kind::Jira { site: site.to_string(), key },
        None => Kind::Other,
    }
}

pub fn alert_of(l: &Live) -> &'static str {
    match (l.kind.as_str(), l.state.as_str()) {
        ("pr", "MERGED") => "merged",
        ("pr", "DECLINED") => "declined",
        ("pr", _) if l.build == "failed" => "failed",
        ("pr", _) if l.reviewers > 0 && l.approvals == l.reviewers => "approved",
        ("pipeline", "FAILED" | "ERROR") => "failed",
        _ => "",
    }
}

fn toned(mut l: Live) -> Live {
    l.tone = match alert_of(&l) {
        "merged" | "approved" => "ok",
        "declined" | "failed" => "err",
        _ if l.state == "SUCCESSFUL" => "ok",
        _ => "info",
    }
    .into();
    l
}

pub fn jira_live(issue: &Value) -> Live {
    let f = &issue["fields"];
    let status = f["status"]["name"].as_str().unwrap_or_default().to_string();
    let assignee = f["assignee"]["displayName"].as_str().unwrap_or_default().to_string();
    let text = if assignee.is_empty() { status.clone() } else { format!("{status} · {assignee}") };
    Live { kind: "jira".into(), status, assignee, text, tone: "info".into(), ..Live::default() }
}

pub fn pr_live(pr: &Value, statuses: &Value) -> Live {
    let state = pr["state"].as_str().unwrap_or_default();
    let reviewers: Vec<&Value> = pr["participants"].as_array().into_iter().flatten().filter(|p| p["role"] == "REVIEWER").collect();
    let approvals = reviewers.iter().filter(|p| p["approved"] == true).count() as u32;
    let states: Vec<&str> = statuses["values"].as_array().into_iter().flatten().filter_map(|s| s["state"].as_str()).collect();
    let build = if states.contains(&"FAILED") {
        "failed"
    } else if states.contains(&"INPROGRESS") {
        "running"
    } else if !states.is_empty() && states.iter().all(|s| *s == "SUCCESSFUL") {
        "ok"
    } else {
        ""
    };
    let text = match state {
        "MERGED" => "merged".to_string(),
        "DECLINED" => "declined".to_string(),
        _ => {
            let mut parts = vec!["open".to_string()];
            if !reviewers.is_empty() {
                parts.push(format!("{approvals}/{} approvals", reviewers.len()));
            }
            parts.extend([("ok", "build ✓"), ("failed", "build ✗"), ("running", "build …")].iter().find(|(b, _)| *b == build).map(|(_, t)| t.to_string()));
            parts.join(" · ")
        }
    };
    toned(Live { kind: "pr".into(), state: state.into(), approvals, reviewers: reviewers.len() as u32, build: build.into(), text, ..Live::default() })
}

pub fn pipeline_live(p: &Value) -> Live {
    let s = &p["state"];
    let state = s["result"]["name"].as_str().or(s["name"].as_str()).unwrap_or_default().to_string();
    toned(Live { kind: "pipeline".into(), text: state.clone(), state, ..Live::default() })
}

pub fn outcome(k: &Kind, got: &[Got]) -> Result<Live, String> {
    let mut bodies = vec![];
    for g in got {
        match g {
            Err(_) => return Err("network".into()),
            Ok((401 | 403, _)) => return Err("refused".into()),
            Ok((s, _)) if !(200..300).contains(s) => return Err(s.to_string()),
            Ok((_, b)) => bodies.push(b),
        }
    }
    match (k, &bodies[..]) {
        (Kind::Jira { .. }, [i]) => Ok(jira_live(i)),
        (Kind::Pr { .. }, [p, s]) => Ok(pr_live(p, s)),
        (Kind::Pipeline { .. }, [p]) => Ok(pipeline_live(p)),
        _ => Err("unsupported".into()),
    }
}

pub fn apply_outcome(d: &mut Data, url: &str, out: Result<Live, String>, account: &str, now: u64) {
    match out {
        Ok(l) => {
            d.live.insert(url.to_string(), Live { at: now, ..l });
        }
        Err(e) => {
            let v = d.live.entry(url.to_string()).or_default();
            v.account = if e == "refused" { account.to_string() } else { String::new() };
            v.error = e;
        }
    }
}

pub fn account_form(site: &str, account: &str) -> (Option<String>, String) {
    if !account.is_empty() {
        return (Some(account.to_string()), "{}".into());
    }
    let site = if site == "bitbucket.org" { BITBUCKET } else { site };
    (None, json!({ "site": site }).to_string())
}

pub fn mark_seen(d: &mut Data, id: &str, now: u64) {
    let Some(t) = d.tasks.iter_mut().find(|t| t.id == id) else { return };
    t.opened = now;
    for l in &mut t.links {
        let v = d.live.get(&l.url);
        l.seen = v.map(|v| v.text.clone()).unwrap_or_default();
        l.seen_alert = v.map(|v| alert_of(v).to_string()).unwrap_or_default();
    }
}

pub fn apply_summary(d: &mut Data, id: &str, key: &str, site: &str, summary: &str) {
    let url = format!("https://{site}/browse/{key}");
    let linked = d.tasks.iter().find(|t| t.id == id).is_some_and(|t| t.links.iter().any(|l| matches!(kind(&l.url), Kind::Jira { key: k, .. } if k == key)));
    if let Some(t) = d.tasks.iter_mut().find(|t| t.id == id)
        && (t.title.is_empty() || t.title == key || t.links.iter().any(|l| l.url == t.title))
    {
        t.title = summary.to_string();
    }
    if !linked {
        link_add(d, id, &url, "");
    }
}

pub fn detail(c: [u32; 5], fr: bool) -> String {
    let p = |n: u32, en: [&str; 2], f: [&str; 2]| format!("{n} {}", (if fr { f } else { en })[(n > 1) as usize]);
    let items = [
        (c[0], p(c[0], ["PR build failed", "PR builds failed"], ["build de PR en échec", "builds de PR en échec"])),
        (c[1], p(c[1], ["pipeline failed", "pipelines failed"], ["pipeline en échec", "pipelines en échec"])),
        (c[2], p(c[2], ["PR approved", "PRs approved"], ["PR approuvée", "PR approuvées"])),
        (c[3], p(c[3], ["PR merged", "PRs merged"], ["PR fusionnée", "PR fusionnées"])),
        (c[4], p(c[4], ["PR declined", "PRs declined"], ["PR refusée", "PR refusées"])),
    ];
    let mut out = String::new();
    for (_, text) in items.iter().filter(|(n, _)| *n > 0) {
        let next = if out.is_empty() { text.clone() } else { format!("{out}, {text}") };
        if next.chars().count() > 60 {
            break;
        }
        out = next;
    }
    out
}

pub fn waiting(d: &Data) -> (u32, String) {
    let (mut tasks, mut c) = (0, [0u32; 5]);
    for t in d.tasks.iter().filter(|t| t.done == 0) {
        let mut hit = false;
        for l in &t.links {
            let Some(v) = d.live.get(&l.url) else { continue };
            match (v.kind.as_str(), alert_of(v)) {
                (_, a) if a.is_empty() || a == l.seen_alert => continue,
                ("pipeline", _) => c[1] += 1,
                (_, "failed") => c[0] += 1,
                (_, "approved") => c[2] += 1,
                (_, "merged") => c[3] += 1,
                _ => c[4] += 1,
            }
            hit = true;
        }
        tasks += hit as u32;
    }
    (tasks, detail(c, fr()))
}

fn field(a: &Account, id: &str) -> String {
    a.fields.iter().find(|(k, _)| k == id).map(|(_, v)| v.clone()).unwrap_or_default()
}

fn request(a: &Account, url: String) -> Request {
    Request {
        method: "GET".into(),
        url,
        headers: vec![
            ("Authorization".into(), format!("Basic {{{{base64:{0}.email:{0}.token}}}}", a.id)),
            ("Accept".into(), "application/json".into()),
        ],
        body: None,
    }
}

fn parse(r: Result<squadron_extension_api::Response, String>) -> Got {
    r.map(|r| (r.status, serde_json::from_str(&r.body).unwrap_or_default()))
}

fn requests(k: &Kind, accounts: &[Account]) -> Result<(String, Vec<Request>), String> {
    let find = |site: &str| accounts.iter().find(|a| field(a, "site") == site).ok_or("no-account".to_string());
    let repo = |ws: &str, repo: &str| format!("https://{BITBUCKET}/2.0/repositories/{ws}/{repo}");
    let (a, reqs) = match k {
        Kind::Jira { site, key } => {
            let a = find(site)?;
            (a, vec![request(a, format!("https://{site}/rest/api/3/issue/{key}?fields=status,assignee"))])
        }
        Kind::Pr { ws, repo: r, id } => {
            let (a, base) = (find(BITBUCKET)?, format!("{}/pullrequests/{id}", repo(ws, r)));
            (a, vec![request(a, base.clone()), request(a, format!("{base}/statuses"))])
        }
        Kind::Pipeline { ws, repo: r, id } => {
            let a = find(BITBUCKET)?;
            (a, vec![request(a, format!("{}/pipelines/{id}", repo(ws, r)))])
        }
        Kind::Other => return Ok((String::new(), vec![])),
    };
    Ok((a.id.clone(), reqs))
}

pub fn pipeline_by_number(list: &Value, n: u64) -> Option<&Value> {
    list["values"].as_array()?.iter().find(|p| p["build_number"].as_u64() == Some(n))
}

fn pipeline_fetch(a: &Account, ws: &str, repo: &str, n: u64) -> Option<Value> {
    let url = format!("https://{BITBUCKET}/2.0/repositories/{ws}/{repo}/pipelines/?sort=-created_on&pagelen=100");
    let Ok((200, list)) = parse(host::fetch(&request(a, url))) else { return None };
    pipeline_by_number(&list, n).cloned()
}

pub fn refresh(d: &mut Data) {
    let accounts = host::accounts();
    let urls: BTreeSet<&String> = d.tasks.iter().filter(|t| t.done == 0).flat_map(|t| t.links.iter().map(|l| &l.url)).collect();
    let (mut reqs, mut plan) = (vec![], vec![]);
    for url in urls.into_iter().filter(|u| !matches!(kind(u), Kind::Other)) {
        let k = kind(url);
        let span = requests(&k, &accounts).map(|(account, r)| {
            let from = reqs.len();
            reqs.extend(r);
            (account, from..reqs.len())
        });
        plan.push((url.clone(), k, span));
    }
    let mut got: Vec<Got> = host::fetch_many(&reqs).into_iter().map(parse).collect();
    for (_, k, span) in &plan {
        let (Kind::Pipeline { ws, repo: r, id }, Ok((acc, range))) = (k, span) else { continue };
        if !matches!(got[range.start], Ok((404, _))) {
            continue;
        }
        let Some(a) = accounts.iter().find(|a| &a.id == acc) else { continue };
        if let Some(p) = pipeline_fetch(a, ws, r, *id) {
            got[range.start] = Ok((200, p));
        }
    }
    let now = crate::now();
    for (url, k, span) in plan {
        let account = span.as_ref().map(|(a, _)| a.clone()).unwrap_or_default();
        apply_outcome(d, &url, span.and_then(|(_, r)| outcome(&k, &got[r])), &account, now);
    }
}

pub fn lookup(d: &mut Data, id: &str, key: &str) {
    let accounts: Vec<Account> = host::accounts().into_iter().filter(|a| field(a, "site") != BITBUCKET).collect();
    let reqs: Vec<Request> = accounts.iter().map(|a| request(a, format!("https://{}/rest/api/3/issue/{key}?fields=summary", field(a, "site")))).collect();
    let found = host::fetch_many(&reqs).into_iter().map(parse).enumerate().find_map(|(i, g)| match g {
        Ok((200, b)) => b["fields"]["summary"].as_str().map(|s| (i, s.to_string())),
        _ => None,
    });
    if let Some((i, summary)) = found {
        apply_summary(d, id, key, &field(&accounts[i], "site"), &summary);
    }
}

pub fn check(a: Account) -> Result<String, String> {
    let call = |url: String| -> Result<(u16, Value), String> {
        let r = host::fetch(&request(&a, url))?;
        Ok((r.status, serde_json::from_str(&r.body).unwrap_or_default()))
    };
    let site = field(&a, "site");
    if site == "bitbucket.org" {
        return Err(json!({ "title": { "en": "Use api.bitbucket.org", "fr": "Indiquez api.bitbucket.org" }, "detail": { "en": "Bitbucket's API is on api.bitbucket.org.", "fr": "L’API de Bitbucket est sur api.bitbucket.org." }, "field": "site" }).to_string());
    }
    if site == BITBUCKET {
        let (s, me) = call(format!("https://{BITBUCKET}/2.0/user"))?;
        let name = me["display_name"].as_str().unwrap_or("?");
        return match s {
            200 => Ok(json!({ "text": { "en": format!("Connected to Bitbucket as {name}"), "fr": format!("Connecté à Bitbucket en tant que {name}") } }).to_string()),
            401 => Err(json!({ "title": { "en": "Bitbucket refused this email and token", "fr": "Bitbucket refuse cet e-mail et ce jeton" }, "detail": { "en": "Use your Atlassian email and an API token with scopes, for Bitbucket.", "fr": "Indiquez votre e-mail Atlassian et un jeton d’API avec des portées, pour Bitbucket." }, "field": "token" }).to_string()),
            403 => Err(json!({ "title": { "en": "The token lacks a scope", "fr": "Il manque une portée au jeton" }, "detail": { "en": "Give it read:user:bitbucket, read:repository:bitbucket, read:pullrequest:bitbucket and read:pipeline:bitbucket.", "fr": "Donnez-lui read:user:bitbucket, read:repository:bitbucket, read:pullrequest:bitbucket et read:pipeline:bitbucket." }, "field": "token" }).to_string()),
            s => Err(format!("Bitbucket answered {s}.")),
        };
    }
    let (s, me) = call(format!("https://{site}/rest/api/3/myself"))?;
    let name = me["displayName"].as_str().unwrap_or("?");
    match s {
        200 => Ok(json!({ "text": { "en": format!("Connected as {name}"), "fr": format!("Connecté en tant que {name}") } }).to_string()),
        401 | 403 => Err(json!({ "title": { "en": "Jira refused this email and token", "fr": "Jira refuse cet e-mail et ce jeton" }, "detail": { "en": "Use your Atlassian email and an API token from id.atlassian.com.", "fr": "Indiquez votre e-mail Atlassian et un jeton d’API créé sur id.atlassian.com." }, "field": "token" }).to_string()),
        404 => Err(json!({ "title": { "en": "No Jira site at this address", "fr": "Aucun site Jira à cette adresse" }, "field": "site" }).to_string()),
        s => Err(format!("Jira answered {s}.")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Data, Link, Task, add, link_add, quick};
    use serde_json::json;

    #[test]
    fn kinds() {
        assert!(matches!(kind("https://globex.atlassian.net/browse/GLX-7"), Kind::Jira { site, key } if site == "globex.atlassian.net" && key == "GLX-7"));
        assert!(matches!(kind("https://globex.atlassian.net/jira/software/c/projects/GLX/boards/1?selectedIssue=GLX-8&x=1"), Kind::Jira { key, .. } if key == "GLX-8"));
        assert!(matches!(kind("https://bitbucket.org/ws/repo/pull-requests/42"), Kind::Pr { ws, repo, id } if (ws.as_str(), repo.as_str(), id) == ("ws", "repo", 42)));
        assert!(matches!(kind("https://bitbucket.org/ws/repo/pipelines/results/7"), Kind::Pipeline { id, .. } if id == 7));
        assert!(matches!(kind("https://github.com/a/b/pull/3"), Kind::Other));
    }

    #[test]
    fn jira_text() {
        let i = json!({ "fields": { "status": { "name": "En revue" }, "assignee": { "displayName": "Robin" } } });
        let l = jira_live(&i);
        assert_eq!((l.kind.as_str(), l.status.as_str(), l.assignee.as_str(), l.text.as_str()), ("jira", "En revue", "Robin", "En revue · Robin"));
        let i = json!({ "fields": { "status": { "name": "En revue" }, "assignee": null } });
        assert_eq!(jira_live(&i).text, "En revue");
    }

    fn pr(state: &str, approved: &[bool]) -> Value {
        json!({ "state": state, "participants": approved.iter().map(|a| json!({ "role": "REVIEWER", "approved": a })).chain([json!({ "role": "PARTICIPANT", "approved": false })]).collect::<Vec<_>>() })
    }

    fn builds(states: &[&str]) -> Value {
        json!({ "values": states.iter().map(|s| json!({ "state": s })).collect::<Vec<_>>() })
    }

    #[test]
    fn pr_alerts() {
        let l = pr_live(&pr("OPEN", &[true, true]), &builds(&["SUCCESSFUL"]));
        assert_eq!((alert_of(&l), l.tone.as_str(), l.text.as_str()), ("approved", "ok", "open · 2/2 approvals · build ✓"));
        assert_eq!((l.state.as_str(), l.approvals, l.reviewers, l.build.as_str()), ("OPEN", 2, 2, "ok"));
        let l = pr_live(&pr("OPEN", &[true, false]), &builds(&["INPROGRESS"]));
        assert_eq!((alert_of(&l), l.build.as_str(), l.text.as_str()), ("", "running", "open · 1/2 approvals · build …"));
        let l = pr_live(&pr("OPEN", &[false]), &builds(&["FAILED", "SUCCESSFUL"]));
        assert_eq!((alert_of(&l), l.tone.as_str(), l.text.as_str()), ("failed", "err", "open · 0/1 approvals · build ✗"));
        let l = pr_live(&pr("MERGED", &[true]), &builds(&[]));
        assert_eq!((alert_of(&l), l.text.as_str()), ("merged", "merged"));
        let l = pr_live(&pr("DECLINED", &[]), &builds(&[]));
        assert_eq!((alert_of(&l), l.tone.as_str()), ("declined", "err"));
        let l = pr_live(&pr("OPEN", &[]), &builds(&[]));
        assert_eq!((alert_of(&l), l.text.as_str()), ("", "open"));
    }

    #[test]
    fn pipeline_number() {
        let list = json!({ "values": [{ "build_number": 9 }, { "build_number": 7, "state": { "name": "PENDING" } }] });
        assert_eq!(pipeline_by_number(&list, 7).map(|p| p["state"]["name"].clone()), Some(json!("PENDING")));
        assert!(pipeline_by_number(&list, 8).is_none());
        assert!(pipeline_by_number(&json!({ "values": "x" }), 7).is_none());
        assert!(pipeline_by_number(&json!({}), 7).is_none());
    }

    #[test]
    fn pipeline_failed() {
        let l = pipeline_live(&json!({ "state": { "name": "COMPLETED", "result": { "name": "FAILED" } } }));
        assert_eq!((alert_of(&l), l.tone.as_str(), l.kind.as_str(), l.state.as_str()), ("failed", "err", "pipeline", "FAILED"));
        let l = pipeline_live(&json!({ "state": { "name": "COMPLETED", "result": { "name": "SUCCESSFUL" } } }));
        assert_eq!((alert_of(&l), l.tone.as_str()), ("", "ok"));
        let l = pipeline_live(&json!({ "state": { "name": "IN_PROGRESS" } }));
        assert_eq!((alert_of(&l), l.state.as_str()), ("", "IN_PROGRESS"));
    }

    const PR: &str = "https://bitbucket.org/ws/repo/pull-requests/42";
    const JIRA: &str = "https://globex.atlassian.net/browse/GLX-7";

    fn task_with(d: &mut Data, urls: &[&str]) -> String {
        let id = add(d, quick("t"), 1);
        for u in urls {
            link_add(d, &id, u, "");
        }
        id
    }

    #[test]
    fn waiting_counts_bitbucket_only() {
        let mut d = Data::default();
        let id = task_with(&mut d, &[JIRA, PR]);
        d.live.insert(JIRA.into(), jira_live(&json!({ "fields": { "status": { "name": "Fini" } } })));
        assert_eq!(waiting(&d).0, 0);
        d.live.insert(PR.into(), pr_live(&pr("MERGED", &[true]), &builds(&[])));
        assert_eq!(waiting(&d), (1, "1 PR merged".to_string()));
        mark_seen(&mut d, &id, 9);
        assert_eq!(waiting(&d).0, 0);
        assert_eq!(d.tasks[0].opened, 9);
        assert_eq!(d.tasks[0].links[0].seen, "Fini");
        d.live.insert(PR.into(), pr_live(&pr("OPEN", &[true]), &builds(&[])));
        assert_eq!(waiting(&d), (1, "1 PR approved".to_string()));
    }

    #[test]
    fn the_count_rings_once_per_alert() {
        let mut d = Data::default();
        let id = task_with(&mut d, &[PR]);
        d.live.insert(PR.into(), pr_live(&pr("OPEN", &[true]), &builds(&["SUCCESSFUL"])));
        assert_eq!(waiting(&d), (1, "1 PR approved".to_string()));
        mark_seen(&mut d, &id, 2);
        d.live.insert(PR.into(), pr_live(&pr("OPEN", &[true]), &builds(&["INPROGRESS"])));
        assert_eq!(waiting(&d).0, 0, "approved, build ✓ then …");
        d.live.insert(PR.into(), pr_live(&pr("OPEN", &[true, false]), &builds(&["FAILED"])));
        assert_eq!(waiting(&d), (1, "1 PR build failed".to_string()));
        mark_seen(&mut d, &id, 3);
        d.live.insert(PR.into(), pr_live(&pr("OPEN", &[true, true]), &builds(&["FAILED"])));
        assert_eq!(waiting(&d).0, 0, "a new approval on a failed build");
        d.live.insert(PR.into(), pr_live(&pr("MERGED", &[true, true]), &builds(&["FAILED"])));
        assert_eq!(waiting(&d), (1, "1 PR merged".to_string()));
    }

    #[test]
    fn waiting_detail_names_each_kind_and_stays_short() {
        let mut d = Data::default();
        let p = "https://bitbucket.org/ws/repo/pipelines/results/3";
        task_with(&mut d, &[PR, p]);
        d.live.insert(PR.into(), pr_live(&pr("OPEN", &[true]), &builds(&[])));
        d.live.insert(p.into(), pipeline_live(&json!({ "state": { "name": "COMPLETED", "result": { "name": "FAILED" } } })));
        let (n, detail) = waiting(&d);
        assert_eq!((n, detail.as_str()), (1, "1 pipeline failed, 1 PR approved"));
        assert!(detail.chars().count() <= 60);
    }

    #[test]
    fn errors_keep_last_state() {
        let mut d = Data::default();
        d.tasks.push(Task { links: vec![Link { url: JIRA.into(), ..Link::default() }], ..Task::default() });
        let good = outcome(&Kind::Other, &[Ok((200, json!({ "fields": { "status": { "name": "En revue" } } })))]);
        assert!(good.is_err());
        let k = kind(JIRA);
        let ok = outcome(&k, &[Ok((200, json!({ "fields": { "status": { "name": "En revue" } } })))]);
        apply_outcome(&mut d, JIRA, ok, "acc1", 5);
        assert_eq!((d.live[JIRA].text.as_str(), d.live[JIRA].at, d.live[JIRA].account.as_str()), ("En revue", 5, ""));
        apply_outcome(&mut d, JIRA, outcome(&k, &[Ok((401, Value::Null))]), "acc1", 6);
        assert_eq!((d.live[JIRA].text.as_str(), d.live[JIRA].error.as_str(), d.live[JIRA].at), ("En revue", "refused", 5));
        assert_eq!(d.live[JIRA].account, "acc1");
        apply_outcome(&mut d, JIRA, outcome(&k, &[Ok((500, Value::Null))]), "acc1", 7);
        assert_eq!((d.live[JIRA].error.as_str(), d.live[JIRA].account.as_str()), ("500", ""));
        apply_outcome(&mut d, JIRA, outcome(&k, &[Err("boom".into())]), "acc1", 8);
        assert_eq!(d.live[JIRA].error, "network");
        apply_outcome(&mut d, JIRA, Err("no-account".into()), "", 9);
        assert_eq!((d.live[JIRA].text.as_str(), d.live[JIRA].error.as_str()), ("En revue", "no-account"));
        apply_outcome(&mut d, PR, Err("no-account".into()), "", 9);
        assert_eq!(d.live[PR].text, "");
    }

    #[test]
    fn connect_an_account_opens_a_form_that_works() {
        assert_eq!(account_form("bitbucket.org", ""), (None, json!({ "site": "api.bitbucket.org" }).to_string()));
        assert_eq!(account_form("acme.atlassian.net", ""), (None, json!({ "site": "acme.atlassian.net" }).to_string()));
        assert_eq!(account_form("bitbucket.org", "acc1"), (Some("acc1".to_string()), "{}".to_string()));
    }

    #[test]
    fn a_jira_summary_names_the_task_and_links_the_ticket_once() {
        let mut d = Data::default();
        let id = add(&mut d, quick("GLX-7"), 1);
        apply_summary(&mut d, &id, "GLX-7", "globex.atlassian.net", "Fix the export");
        assert_eq!((d.tasks[0].title.as_str(), d.tasks[0].links.len()), ("Fix the export", 1));
        assert_eq!(d.tasks[0].links[0].url, JIRA);
        apply_summary(&mut d, &id, "GLX-7", "globex.atlassian.net", "Fix the export");
        assert_eq!(d.tasks[0].links.len(), 1);
    }

    #[test]
    fn detail_in_both_languages_never_cuts_an_item() {
        assert_eq!(detail([0, 1, 1, 0, 0], false), "1 pipeline failed, 1 PR approved");
        assert_eq!(detail([0, 1, 2, 0, 0], true), "1 pipeline en échec, 2 PR approuvées");
        assert_eq!(detail([0, 2, 2, 0, 0], false), "2 pipelines failed, 2 PRs approved");
        assert_eq!(detail([2, 0, 0, 2, 2], false), "2 PR builds failed, 2 PRs merged, 2 PRs declined");
        assert_eq!(detail([1, 0, 0, 2, 2], true), "1 build de PR en échec, 2 PR fusionnées, 2 PR refusées");
        for fr in [false, true] {
            let d = detail([2, 2, 2, 2, 2], fr);
            assert!(d.chars().count() <= 60, "{d}");
            assert!(d.ends_with("approved") || d.ends_with("approuvées") || d.ends_with("échec") || d.ends_with("failed"), "{d}");
        }
        assert_eq!(detail([2, 2, 2, 2, 2], true), "2 builds de PR en échec, 2 pipelines en échec");
        assert_eq!(detail([2, 2, 2, 2, 2], false), "2 PR builds failed, 2 pipelines failed, 2 PRs approved");
    }

    #[test]
    fn a_typed_title_survives_the_jira_lookup() {
        let mut d = Data::default();
        let id = add(&mut d, quick("GLX-7 fix export"), 1);
        apply_summary(&mut d, &id, "GLX-7", "globex.atlassian.net", "Summary");
        assert_eq!(d.tasks[0].title, "GLX-7 fix export");
        assert_eq!(d.tasks[0].links.len(), 1);
        let id = add(&mut d, quick(JIRA), 1);
        apply_summary(&mut d, &id, "GLX-7", "globex.atlassian.net", "Summary");
        assert_eq!(d.tasks[0].title, "Summary");
    }
}
