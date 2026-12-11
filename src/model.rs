use crate::live::Live;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct Note {
    pub text: String,
    pub by: String,
    pub agent: bool,
    pub at: u64,
}

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct Link {
    pub url: String,
    pub title: String,
    pub seen: String,
    pub seen_alert: String,
}

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct Task {
    pub id: String,
    pub title: String,
    pub key: String,
    pub project: String,
    pub now: Note,
    pub next: Note,
    pub waiting: Note,
    pub links: Vec<Link>,
    pub agents: Vec<String>,
    pub detached: Vec<String>,
    pub opened: u64,
    pub done: u64,
    pub created: u64,
}

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct Follow {
    pub id: String,
    pub client: String,
    pub title: String,
    pub url: String,
}

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct Group {
    pub id: String,
    pub hash: String,
    pub work: bool,
    pub at: u64,
}

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct Data {
    pub tasks: Vec<Task>,
    pub follows: Vec<Follow>,
    pub groups: Vec<Group>,
    pub live: BTreeMap<String, Live>,
}

#[derive(Default, Debug)]
pub struct Quick {
    pub key: String,
    pub url: String,
    pub title: String,
}

pub fn load() -> Data {
    use squadron_extension_api::host::{state_get, state_set};
    load_with(state_get, state_set)
}

fn load_with(get: impl Fn(&str) -> Option<String>, set: impl Fn(&str, Option<&str>)) -> Data {
    let Some(raw) = get("data") else { return Data::default() };
    serde_json::from_str(&raw).unwrap_or_else(|_| {
        if get("data.bad").is_none() {
            set("data", None);
            set("data.bad", Some(&raw));
        }
        Data::default()
    })
}

pub fn save(d: &mut Data) {
    prune(d, crate::now(), 900_000);
    squadron_extension_api::host::state_set("data", Some(&serde_json::to_string(d).unwrap_or_default()));
}

pub fn prune(d: &mut Data, now: u64, max: usize) {
    d.tasks.retain(|t| t.done == 0 || now.saturating_sub(t.done) <= 90 * 86400);
    while serde_json::to_string(d).map_or(0, |s| s.len()) > max {
        let oldest_done = d.tasks.iter().enumerate().filter(|(_, t)| t.done != 0).min_by_key(|(_, t)| t.done).map(|(i, _)| i);
        if let Some(i) = oldest_done {
            d.tasks.remove(i);
        } else if let Some(k) = d.live.iter().min_by_key(|(_, l)| l.at).map(|(k, _)| k.clone()) {
            d.live.remove(&k);
        } else {
            break;
        }
    }
}

pub fn jira_key(text: &str) -> Option<String> {
    let b = text.as_bytes();
    let word = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
    for i in 0..b.len() {
        if !b[i].is_ascii_uppercase() || (i > 0 && word(b[i - 1])) {
            continue;
        }
        let mut j = i + 1;
        while j < b.len() && (b[j].is_ascii_uppercase() || b[j].is_ascii_digit() || b[j] == b'_') {
            j += 1;
        }
        if j == i + 1 || j >= b.len() || b[j] != b'-' {
            continue;
        }
        let mut k = j + 1;
        while k < b.len() && b[k].is_ascii_digit() {
            k += 1;
        }
        if k > j + 1 && (k == b.len() || !word(b[k])) {
            return Some(text[i..k].to_string());
        }
    }
    None
}

pub fn quick(text: &str) -> Quick {
    let text = text.trim();
    if text.starts_with("https://") && !text.contains(char::is_whitespace) {
        let key = match crate::live::kind(text) {
            crate::live::Kind::Jira { key, .. } => key,
            _ => String::new(),
        };
        return Quick { key, url: text.to_string(), title: String::new() };
    }
    let key = jira_key(text).unwrap_or_default();
    if key == text {
        return Quick { key, ..Quick::default() };
    }
    Quick { key, url: String::new(), title: text.to_string() }
}

pub fn add(d: &mut Data, q: Quick, now: u64) -> String {
    if q.key.is_empty() && q.url.is_empty() && q.title.is_empty() {
        return String::new();
    }
    let mut n = d.tasks.len();
    let id = loop {
        let id = format!("t{now}{n}");
        if !d.tasks.iter().any(|t| t.id == id) {
            break id;
        }
        n += 1;
    };
    let title = [&q.title, &q.key, &q.url].into_iter().find(|s| !s.is_empty()).cloned().unwrap_or_default();
    let links = if q.url.is_empty() { vec![] } else { vec![Link { url: q.url, ..Link::default() }] };
    d.tasks.insert(0, Task { id: id.clone(), title, key: q.key, links, created: now, ..Task::default() });
    id
}

pub fn edit(d: &mut Data, id: &str, field: &str, text: &str, agent: Option<&str>, now: u64) -> Result<(), String> {
    let t = d.tasks.iter_mut().find(|t| t.id == id).ok_or("unknown task")?;
    let note = Note { text: text.to_string(), by: agent.unwrap_or_default().to_string(), agent: agent.is_some(), at: now };
    match field {
        "title" => t.title = text.to_string(),
        "project" => t.project = text.to_string(),
        "now" => t.now = note,
        "next" => t.next = note,
        "waiting" => t.waiting = note,
        _ => return Err(format!("unknown field {field}")),
    }
    Ok(())
}

pub fn move_to(d: &mut Data, id: &str, index: usize) {
    if let Some(from) = d.tasks.iter().position(|t| t.id == id) {
        let t = d.tasks.remove(from);
        let at = d.tasks.iter().enumerate().filter(|(_, x)| x.done == 0).nth(index).map(|(i, _)| i);
        d.tasks.insert(at.unwrap_or(d.tasks.len()), t);
    }
}

pub fn finish(d: &mut Data, id: &str, done: bool, now: u64) {
    if let Some(t) = d.tasks.iter_mut().find(|t| t.id == id) {
        t.done = if done { now } else { 0 };
    }
}

pub fn delete(d: &mut Data, id: &str) {
    d.tasks.retain(|t| t.id != id);
}

pub fn rename_client(d: &mut Data, from: &str, to: &str) {
    let to = to.trim();
    if to.is_empty() {
        return;
    }
    d.follows.iter_mut().filter(|f| f.client == from).for_each(|f| f.client = to.to_string());
}

pub fn delete_client(d: &mut Data, client: &str) {
    d.follows.retain(|f| f.client != client);
}

pub fn link_add(d: &mut Data, id: &str, url: &str, title: &str) {
    if let Some(t) = d.tasks.iter_mut().find(|t| t.id == id)
        && url.starts_with("https://")
        && !t.links.iter().any(|l| l.url == url)
    {
        t.links.push(Link { url: url.to_string(), title: title.to_string(), ..Link::default() });
    }
}

pub fn link_rename(d: &mut Data, id: &str, url: &str, title: &str) {
    if let Some(l) = d.tasks.iter_mut().find(|t| t.id == id).and_then(|t| t.links.iter_mut().find(|l| l.url == url)) {
        l.title = title.to_string();
    }
}

pub fn link_remove(d: &mut Data, id: &str, url: &str) {
    if let Some(t) = d.tasks.iter_mut().find(|t| t.id == id) {
        t.links.retain(|l| l.url != url);
    }
}

pub fn follow_add(d: &mut Data, client: &str, url: &str, title: &str, now: u64) {
    if !url.starts_with("https://") || client.trim().is_empty() {
        return;
    }
    let mut n = d.follows.len();
    let id = loop {
        let id = format!("f{now}{n}");
        if !d.follows.iter().any(|f| f.id == id) {
            break id;
        }
        n += 1;
    };
    d.follows.push(Follow { id, client: client.trim().to_string(), title: title.to_string(), url: url.to_string() });
}

pub fn follow_edit(d: &mut Data, id: &str, client: &str, title: &str) {
    if let Some(f) = d.follows.iter_mut().find(|f| f.id == id) {
        f.title = title.to_string();
        if !client.trim().is_empty() {
            f.client = client.trim().to_string();
        }
    }
}

pub fn follow_remove(d: &mut Data, id: &str) {
    d.follows.retain(|f| f.id != id);
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAY: u64 = 86400;

    fn q(text: &str) -> Quick {
        quick(text)
    }

    #[test]
    fn quick_reads_a_key() {
        let r = q("ACME-12");
        assert_eq!((r.key.as_str(), r.url.as_str(), r.title.as_str()), ("ACME-12", "", ""));
    }

    #[test]
    fn quick_reads_a_jira_url() {
        for u in ["https://acme.atlassian.net/browse/ACME-12", "https://x.atlassian.net/jira/software/c/projects/ACME/boards/12?selectedIssue=ACME-12"] {
            let r = q(u);
            assert_eq!((r.key.as_str(), r.url.as_str()), ("ACME-12", u));
        }
    }

    #[test]
    fn quick_keeps_other_links_and_text() {
        let r = q("https://acme.atlassian.net/wiki/spaces/ACME/pages/42/ACME-12+release+notes");
        assert_eq!((r.key.as_str(), r.title.as_str()), ("", ""));
        let r = q("https://docs.example.com/x");
        assert_eq!((r.key.as_str(), r.url.as_str()), ("", "https://docs.example.com/x"));
        let r = q("Préparer la démo");
        assert_eq!((r.key.as_str(), r.url.as_str(), r.title.as_str()), ("", "", "Préparer la démo"));
    }

    #[test]
    fn keys_are_whole_words() {
        assert_eq!(jira_key("voir ACME-120 et ACME-12").as_deref(), Some("ACME-120"));
        assert_eq!(jira_key("xACME-12"), None);
        assert_eq!(jira_key("ACME-12x"), None);
        assert_eq!(jira_key("A-1"), None);
    }

    #[test]
    fn new_tasks_go_on_top() {
        let mut d = Data::default();
        let a = add(&mut d, q("un"), 10);
        let b = add(&mut d, q("deux"), 10);
        assert_ne!(a, b);
        assert_eq!(d.tasks[0].id, b);
        add(&mut d, q("GLX-7"), 10);
        assert_eq!(d.tasks[0].title, "GLX-7");
        assert!(d.tasks[0].links.is_empty());
    }

    #[test]
    fn edit_touches_one_field() {
        let mut d = Data::default();
        let id = add(&mut d, q("t"), 1);
        edit(&mut d, &id, "now", "Export prêt", Some("ACME-12 export"), 5).unwrap();
        edit(&mut d, &id, "next", "Appeler Alex", None, 9).unwrap();
        edit(&mut d, &id, "waiting", "Sam", Some(""), 9).unwrap();
        let t = &d.tasks[0];
        assert_eq!((t.now.by.as_str(), t.now.agent, t.now.text.as_str(), t.now.at), ("ACME-12 export", true, "Export prêt", 5));
        assert_eq!((t.next.text.as_str(), t.next.agent, t.next.at), ("Appeler Alex", false, 9));
        assert_eq!((t.waiting.by.as_str(), t.waiting.agent), ("", true));
        assert!(edit(&mut d, &id, "bogus", "x", None, 9).is_err());
        assert!(edit(&mut d, "nope", "title", "x", None, 9).is_err());
    }

    #[test]
    fn move_and_finish() {
        let mut d = Data::default();
        let ids: Vec<String> = ["a", "b", "c"].iter().map(|s| add(&mut d, q(s), 1)).collect();
        move_to(&mut d, &ids[2], 2);
        assert_eq!(d.tasks[2].id, ids[2]);
        finish(&mut d, &ids[2], true, 77);
        assert_eq!(d.tasks[2].done, 77);
        finish(&mut d, &ids[2], false, 99);
        assert_eq!(d.tasks[2].done, 0);
    }

    #[test]
    fn delete_removes_only_that_task() {
        let mut d = Data::default();
        let ids: Vec<String> = ["a", "b"].iter().map(|s| add(&mut d, q(s), 1)).collect();
        delete(&mut d, &ids[0]);
        delete(&mut d, "nope");
        assert_eq!(d.tasks.len(), 1);
        assert_eq!(d.tasks[0].id, ids[1]);
    }

    #[test]
    fn rename_client_moves_follow_ups_and_merges() {
        let mut d = Data::default();
        follow_add(&mut d, "ACME", "https://acme.test/a", "", 1);
        follow_add(&mut d, "ACME", "https://acme.test/b", "", 1);
        follow_add(&mut d, "Globex", "https://globex.test/a", "", 1);
        rename_client(&mut d, "ACME", "  ACME Corp ");
        assert_eq!(d.follows.iter().map(|f| f.client.as_str()).collect::<Vec<_>>(), ["ACME Corp", "ACME Corp", "Globex"]);
        rename_client(&mut d, "ACME Corp", "   ");
        assert_eq!(d.follows[0].client, "ACME Corp");
        rename_client(&mut d, "Globex", "ACME Corp");
        assert!(d.follows.iter().all(|f| f.client == "ACME Corp"));
    }

    #[test]
    fn delete_client_removes_all_its_follow_ups() {
        let mut d = Data::default();
        follow_add(&mut d, "ACME", "https://acme.test/a", "", 1);
        follow_add(&mut d, "ACME", "https://acme.test/b", "", 1);
        follow_add(&mut d, "Globex", "https://globex.test/a", "", 1);
        delete_client(&mut d, "ACME");
        assert_eq!(d.follows.len(), 1);
        assert_eq!(d.follows[0].client, "Globex");
    }

    #[test]
    fn move_counts_open_tasks_only() {
        let mut d = Data::default();
        let ids: Vec<String> = ["a", "b", "c", "d"].iter().map(|s| add(&mut d, q(s), 1)).collect();
        finish(&mut d, &ids[1], true, 5);
        let order = |d: &Data| d.tasks.iter().map(|t| t.title.as_str()).collect::<String>();
        assert_eq!(order(&d), "dcba");
        move_to(&mut d, &ids[0], 0);
        assert_eq!(order(&d), "adcb");
        move_to(&mut d, &ids[3], 2);
        assert_eq!(order(&d), "acbd");
    }

    #[test]
    fn links_by_url() {
        let mut d = Data::default();
        let id = add(&mut d, q("t"), 1);
        link_add(&mut d, &id, "http://no", "");
        link_add(&mut d, &id, "https://a", "A");
        link_add(&mut d, &id, "https://a", "dup");
        link_rename(&mut d, &id, "https://a", "B");
        assert_eq!((d.tasks[0].links.len(), d.tasks[0].links[0].title.as_str()), (1, "B"));
        link_remove(&mut d, &id, "https://a");
        assert!(d.tasks[0].links.is_empty());
    }

    #[test]
    fn prune_drops_old_done_tasks_first() {
        let now = 1000 * DAY;
        let mut d = Data::default();
        for (title, done) in [("old", now - 91 * DAY), ("recent", now - 89 * DAY), ("open", 0)] {
            let id = add(&mut d, q(title), now);
            finish(&mut d, &id, done != 0, done);
        }
        prune(&mut d, now, usize::MAX);
        let titles: Vec<_> = d.tasks.iter().map(|t| t.title.as_str()).collect();
        assert_eq!(titles, ["open", "recent"]);

        let id = add(&mut d, q("done2"), now);
        finish(&mut d, &id, true, now - DAY);
        for i in 0..3 {
            d.live.insert(format!("https://l{i}"), Live { at: i, ..Live::default() });
        }
        let open_only = serde_json::to_string(&Data { tasks: vec![d.tasks.iter().find(|t| t.done == 0).unwrap().clone()], ..Data::default() }).unwrap().len();
        prune(&mut d, now, open_only + 5);
        assert!(d.live.is_empty());
        assert_eq!(d.tasks.len(), 1);
        assert_eq!(d.tasks[0].title, "open");
        prune(&mut d, now, 0);
        assert_eq!(d.tasks.len(), 1);
    }

    fn size(d: &Data) -> usize {
        serde_json::to_string(d).unwrap().len()
    }

    fn with_done(titles_done: &[(&str, u64)]) -> Data {
        let mut d = Data::default();
        add(&mut d, q("open"), 1);
        for (t, done) in titles_done {
            let id = add(&mut d, q(t), 1);
            finish(&mut d, &id, true, *done);
        }
        d
    }

    #[test]
    fn prune_over_the_cap_by_a_little_drops_only_the_oldest_done() {
        let now = 1000 * DAY;
        let mut d = with_done(&[("older", now - 3 * DAY), ("newer", now - DAY)]);
        for i in 0..3 {
            d.live.insert(format!("https://l{i}"), Live { at: i, ..Live::default() });
        }
        let mut expect = d.clone();
        expect.tasks.retain(|t| t.title != "older");
        prune(&mut d, now, size(&expect));
        assert_eq!(d.live.len(), 3);
        let titles: Vec<_> = d.tasks.iter().map(|t| t.title.as_str()).collect();
        assert_eq!(titles, ["newer", "open"]);
    }

    #[test]
    fn prune_drops_the_oldest_live_entry_first_once_no_done_task_is_left() {
        let mut d = with_done(&[]);
        for i in 1..=3 {
            d.live.insert(format!("https://l{i}"), Live { at: i, ..Live::default() });
        }
        let mut expect = d.clone();
        expect.live.remove("https://l1");
        prune(&mut d, 1000 * DAY, size(&expect));
        let keys: Vec<_> = d.live.keys().map(String::as_str).collect();
        assert_eq!(keys, ["https://l2", "https://l3"]);
        assert_eq!(d.tasks.len(), 1);
    }

    #[test]
    fn unreadable_data_is_kept_aside_even_when_large() {
        use std::cell::RefCell;
        let store = RefCell::new(BTreeMap::from([("data".to_string(), format!("{{{}", "x".repeat(600_000)))]));
        let get = |k: &str| store.borrow().get(k).cloned();
        let set = |k: &str, v: Option<&str>| {
            let mut s = store.borrow_mut();
            let others: usize = s.iter().filter(|(x, _)| *x != k).map(|(_, v)| v.len()).sum();
            match v {
                None => drop(s.remove(k)),
                Some(v) if others + v.len() <= 1_000_000 => drop(s.insert(k.to_string(), v.to_string())),
                Some(_) => {}
            }
        };
        assert!(load_with(get, set).tasks.is_empty());
        assert_eq!(store.borrow().get("data.bad").map(String::len), Some(600_001));
        assert!(!store.borrow().contains_key("data"));
        store.borrow_mut().insert("data".into(), "{oops".into());
        load_with(get, set);
        assert_eq!(store.borrow().get("data.bad").map(String::len), Some(600_001), "an older backup is kept");
    }

    #[test]
    fn blank_text_adds_no_task() {
        let mut d = Data::default();
        assert_eq!(add(&mut d, q("  "), 1), "");
        assert!(d.tasks.is_empty());
    }

    #[test]
    fn follows_are_edited() {
        let mut d = Data::default();
        follow_add(&mut d, "Acme", "https://acme.test/a", "A", 5);
        follow_add(&mut d, "Acme", "https://acme.test/b", "", 5);
        follow_add(&mut d, "Acme", "http://acme.test/c", "", 5);
        follow_add(&mut d, "Acme", "javascript:1", "", 5);
        assert_eq!(d.follows.len(), 2);
        assert_ne!(d.follows[0].id, d.follows[1].id);
        let id = d.follows[0].id.clone();
        follow_edit(&mut d, &id, "Globex", "Renamed");
        assert_eq!((d.follows[0].client.as_str(), d.follows[0].title.as_str()), ("Globex", "Renamed"));
        follow_remove(&mut d, &id);
        assert_eq!(d.follows.len(), 1);
        assert_eq!(d.follows[0].url, "https://acme.test/b");
    }
}
