use crate::model::{Data, Follow, Group, Link, Task, jira_key};
use serde_json::{Value, json};
use squadron_extension_api::host;
use std::cell::RefCell;

thread_local! {
    static LAST: RefCell<Option<Value>> = const { RefCell::new(None) };
}

fn args(d: &Data, read: &[String], profile: &str) -> Value {
    let skip: Vec<&str> = d.groups.iter().map(|g| g.id.as_str()).filter(|id| !read.iter().any(|r| r == id)).collect();
    let hashes: Vec<&str> = d.groups.iter().filter(|g| !g.work).map(|g| g.hash.as_str()).collect();
    let mut v = json!({ "read": read, "skip": skip, "skip_hashes": hashes });
    if !profile.is_empty() {
        v["profile"] = json!(profile);
    }
    v
}

fn parse_output(code: i32, stdout: &str) -> Result<Value, String> {
    let v: Value = serde_json::from_str(stdout).map_err(|_| "no-start".to_string())?;
    if let Some(e) = v["error"].as_str() {
        return Err(e.to_string());
    }
    if code == 0 { Ok(v) } else { Err("unreadable".into()) }
}

pub fn scan(d: &Data, read: &[String]) -> Result<Value, String> {
    let profile = serde_json::from_str::<Value>(&host::options()).ok().and_then(|o| o["chrome-profile"].as_str().map(String::from)).unwrap_or_default();
    let out = host::exec_input("./bin/chrome-groups", &[], None, &args(d, read, &profile).to_string())?;
    parse_output(out.code, &out.stdout)
}

pub fn rescan(d: &Data) {
    let v = scan(d, &[]).unwrap_or_else(|e| json!({ "error": e }));
    LAST.with(|l| *l.borrow_mut() = Some(v));
}

pub fn fields() -> Value {
    LAST.with(|l| fields_of(l.borrow().as_ref()))
}

fn fields_of(last: Option<&Value>) -> Value {
    let v = last.cloned().unwrap_or_default();
    let mut inbox: Vec<Value> = v["groups"].as_array().into_iter().flatten().map(|g| json!({ "id": g["id"], "name": g["name"], "hash": g["hash"] })).collect();
    inbox.reverse();
    json!({
        "inbox": inbox,
        "unnamed": v["unnamed"].as_u64().unwrap_or(0),
        "chromeAt": v["at"].as_u64().unwrap_or(0),
        "chromeError": v["error"].as_str().unwrap_or_default(),
    })
}

pub fn classify(d: &mut Data, id: &str, work: bool, now: u64) -> Result<(), String> {
    let last = LAST.with(|l| l.borrow().clone().unwrap_or_default());
    classify_with(d, id, work, now, &last, scan)?;
    LAST.with(|l| {
        if let Some(gs) = l.borrow_mut().as_mut().and_then(|v| v["groups"].as_array_mut()) {
            gs.retain(|g| g["id"] != id);
        }
    });
    Ok(())
}

pub fn reply(id: &str, work: bool, r: &Result<(), String>, fr: bool) -> Value {
    let text = match r.as_ref().err().map(String::as_str) {
        None => return json!({ "type": "classified", "id": id, "ok": true, "work": work }),
        Some("unknown group" | "group is gone") => ["This group is no longer in Chrome: import from Chrome again.", "Ce groupe n’est plus dans Chrome\u{a0}: importez de nouveau depuis Chrome."],
        Some("already classified") => ["This group is already sorted.", "Ce groupe est déjà classé."],
        Some(_) => ["Chrome could not be read: try again.", "Impossible de lire Chrome\u{a0}: réessayez."],
    };
    json!({ "type": "error", "text": text[fr as usize] })
}

fn classify_with(d: &mut Data, id: &str, work: bool, now: u64, last: &Value, fetch: impl FnOnce(&Data, &[String]) -> Result<Value, String>) -> Result<(), String> {
    let known = |v: &Value| v["groups"].as_array().into_iter().flatten().find(|g| g["id"] == id).cloned();
    let hash = known(last).and_then(|g| g["hash"].as_str().map(String::from)).ok_or("unknown group")?;
    if d.groups.iter().any(|g| g.id == id) {
        return Err("already classified".into());
    }
    if work {
        let g = known(&fetch(d, &[id.to_string()])?).ok_or("group is gone")?;
        import(d, &g, now);
    }
    d.groups.push(Group { id: id.to_string(), hash, work, at: now });
    Ok(())
}

fn decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        let hex = (b[i] == b'%' && i + 2 < b.len()).then(|| s.get(i + 1..i + 3).and_then(|h| u8::from_str_radix(h, 16).ok())).flatten();
        match (b[i], hex) {
            (_, Some(v)) => {
                out.push(v);
                i += 3;
            }
            (b'+', _) => {
                out.push(b' ');
                i += 1;
            }
            (c, _) => {
                out.push(c);
                i += 1;
            }
        }
    }
    String::from_utf8(out).unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned())
}

fn google_query(url: &str) -> Option<String> {
    let rest = url.strip_prefix("https://").or_else(|| url.strip_prefix("http://"))?;
    let (host, path) = rest.split_once('/')?;
    let tld = host.strip_prefix("www.").unwrap_or(host).strip_prefix("google.")?;
    let query = path.strip_prefix("search?")?.split('#').next()?;
    let q = query.split('&').find_map(|p| p.strip_prefix("q="))?;
    (!tld.is_empty()).then(|| decode(q)).filter(|q| !q.is_empty())
}

fn tabs(g: &Value) -> Vec<Link> {
    let mut v: Vec<Link> = g["tabs"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|t| {
            let url = t["url"].as_str().filter(|u| u.starts_with("http://") || u.starts_with("https://"))?;
            let title = google_query(url).or_else(|| t["title"].as_str().filter(|s| !s.is_empty()).map(String::from)).unwrap_or_else(|| url.to_string());
            Some(Link { url: url.to_string(), title, ..Link::default() })
        })
        .collect();
    v.reverse();
    v
}

fn fresh_id(prefix: char, now: u64, taken: impl Fn(&str) -> bool) -> String {
    (0..).map(|n| format!("{prefix}{now}{n}")).find(|id| !taken(id)).unwrap_or_default()
}

pub fn import(d: &mut Data, g: &Value, now: u64) {
    let name = g["name"].as_str().unwrap_or_default();
    let links = tabs(g);
    if let Some(client) = name.strip_prefix('♨') {
        for l in links {
            let id = fresh_id('f', now, |id| d.follows.iter().any(|f| f.id == id));
            d.follows.push(Follow { id, client: client.trim().to_string(), title: l.title, url: l.url });
        }
        return;
    }
    let id = fresh_id('t', now, |id| d.tasks.iter().any(|t| t.id == id));
    let at = d.tasks.iter().rposition(|t| t.done == 0).map_or(0, |i| i + 1);
    let task = Task { id, title: name.to_string(), key: jira_key(name).unwrap_or_default(), links, created: now, ..Task::default() };
    d.tasks.insert(at, task);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn group(name: &str, tabs: &[(&str, &str)]) -> Value {
        json!({ "id": name, "name": name, "hash": format!("h{name}"), "tabs": tabs.iter().map(|(u, t)| json!({ "url": u, "title": t })).collect::<Vec<_>>() })
    }

    #[test]
    fn imports_a_work_group_as_a_task() {
        let mut d = Data::default();
        import(&mut d, &group("ACME-12 Export", &[("https://jira/ACME-12", "Jira"), ("https://git/pr/1", "PR")]), 5);
        let t = &d.tasks[0];
        assert_eq!((t.title.as_str(), t.key.as_str()), ("ACME-12 Export", "ACME-12"));
        assert_eq!(t.links.iter().map(|l| l.title.as_str()).collect::<Vec<_>>(), ["PR", "Jira"]);
    }

    #[test]
    fn imports_a_follow_group_by_client() {
        let mut d = Data::default();
        import(&mut d, &group("♨ Globex", &[("https://a", "A"), ("https://b", "B")]), 5);
        assert_eq!(d.follows.len(), 2);
        assert!(d.follows.iter().all(|f| f.client == "Globex"));
        assert_eq!(d.follows[0].url, "https://b");
        assert_ne!(d.follows[0].id, d.follows[1].id);
        assert!(d.tasks.is_empty());
    }

    #[test]
    fn google_search_titled_by_query() {
        let mut d = Data::default();
        import(&mut d, &group("x", &[("https://www.google.com/search?q=vps+pricing&sca_esv=1", "vps pricing - Google"), ("https://google.fr/search?hl=fr&q=caf%C3%A9%ZZ%E9", "t")]), 5);
        assert_eq!(d.tasks[0].links[0].title, "café%ZZ\u{fffd}");
        assert_eq!(d.tasks[0].links[1].title, "vps pricing");
    }

    #[test]
    fn only_web_tabs_and_empty_titles_become_the_url() {
        let mut d = Data::default();
        import(&mut d, &group("x", &[("chrome://newtab", "N"), ("file:///a", "F"), ("about:blank", ""), ("http://a", ""), ("https://b", "B")]), 5);
        let l: Vec<_> = d.tasks[0].links.iter().map(|l| (l.url.as_str(), l.title.as_str())).collect();
        assert_eq!(l, [("https://b", "B"), ("http://a", "http://a")]);
    }

    #[test]
    fn imported_tasks_follow_open_tasks() {
        let mut d = Data::default();
        for (i, done) in [0, 9].into_iter().enumerate() {
            d.tasks.push(Task { id: format!("o{i}"), done, ..Task::default() });
        }
        import(&mut d, &group("n", &[]), 5);
        assert_eq!(d.tasks[1].title, "n");
        assert_eq!(d.tasks.len(), 3);
    }

    fn last() -> Value {
        json!({ "at": 7, "unnamed": 2, "groups": [group("A", &[]), group("B", &[]), group("C", &[])] })
    }

    #[test]
    fn inbox_lowest_first() {
        let f = fields_of(Some(&last()));
        let names: Vec<_> = f["inbox"].as_array().unwrap().iter().map(|g| g["name"].as_str().unwrap()).collect();
        assert_eq!(names, ["C", "B", "A"]);
        assert_eq!((f["unnamed"].as_u64(), f["chromeAt"].as_u64(), f["chromeError"].as_str()), (Some(2), Some(7), Some("")));
        assert_eq!(fields_of(Some(&json!({ "error": "no-session" })))["chromeError"], "no-session");
    }

    fn no_fetch(_: &Data, _: &[String]) -> Result<Value, String> {
        panic!("private must not read tabs")
    }

    #[test]
    fn private_keeps_no_name() {
        let mut d = Data::default();
        let last = json!({ "groups": [{ "id": "i1", "name": "Secret", "hash": "h1", "tabs": [] }] });
        classify_with(&mut d, "i1", false, 5, &last, no_fetch).unwrap();
        assert!(!serde_json::to_string(&d).unwrap().contains("Secret"));
        assert_eq!((d.groups[0].hash.as_str(), d.groups[0].work), ("h1", false));
        assert!(d.tasks.is_empty());
    }

    fn last_with(name: &str) -> Value {
        json!({ "groups": [group(name, &[])] })
    }

    #[test]
    fn work_imports_and_takes_the_hash_from_the_scan() {
        let mut d = Data::default();
        let fetch = |d: &Data, read: &[String]| {
            assert_eq!(read, ["W"]);
            assert!(args(d, read, "").get("profile").is_none());
            Ok(json!({ "groups": [group("W", &[("https://a", "A")])] }))
        };
        classify_with(&mut d, "W", true, 5, &last_with("W"), fetch).unwrap();
        assert_eq!((d.tasks[0].title.as_str(), d.groups[0].hash.as_str(), d.groups[0].work), ("W", "hW", true));
    }

    #[test]
    fn unknown_or_classified_ids_are_refused() {
        let mut d = Data::default();
        assert!(classify_with(&mut d, "nope", true, 5, &last_with("W"), no_fetch).is_err());
        classify_with(&mut d, "W", false, 5, &last_with("W"), no_fetch).unwrap();
        assert!(classify_with(&mut d, "W", true, 5, &last_with("W"), no_fetch).is_err());
        assert_eq!(d.groups.len(), 1);
    }

    #[test]
    fn the_page_hears_how_a_classification_ended() {
        assert_eq!(reply("g1", true, &Ok(()), false), json!({ "type": "classified", "id": "g1", "ok": true, "work": true }));
        assert_eq!(reply("g1", true, &Err("group is gone".into()), false)["text"], "This group is no longer in Chrome: import from Chrome again.");
        assert_eq!(reply("g1", false, &Err("already classified".into()), true), json!({ "type": "error", "text": "Ce groupe est déjà classé." }));
        assert_eq!(reply("g1", true, &Err("no-session".into()), true)["text"], "Impossible de lire Chrome\u{a0}: réessayez.");
    }

    #[test]
    fn scan_input_skips_classified_groups_except_read() {
        let mut d = Data::default();
        d.groups = vec![Group { id: "a".into(), hash: "ha".into(), work: false, at: 1 }, Group { id: "b".into(), hash: "hb".into(), work: true, at: 1 }];
        let v = args(&d, &["b".to_string()], "/p");
        assert_eq!(v, json!({ "read": ["b"], "skip": ["a"], "skip_hashes": ["ha"], "profile": "/p" }));
    }

    #[test]
    fn script_output_becomes_a_scan_or_an_error() {
        assert_eq!(parse_output(1, r#"{"error":"no-session"}"#), Err("no-session".into()));
        assert_eq!(parse_output(1, "boom"), Err("no-start".into()));
        assert_eq!(parse_output(127, ""), Err("no-start".into()));
        assert_eq!(parse_output(1, r#"{"error":"unreadable"}"#), Err("unreadable".into()));
        assert_eq!(parse_output(0, r#"{"at":1,"groups":[],"unnamed":0}"#).unwrap()["at"], 1);
    }
}
