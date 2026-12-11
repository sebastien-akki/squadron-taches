use crate::live::{Kind, Live, kind};
use crate::model::{Data, Task, edit};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::BTreeMap;

#[derive(Deserialize, Clone, Default)]
#[serde(default)]
pub struct Act {
    pub id: String,
    pub name: String,
    pub status: String,
    pub waiting: Option<String>,
    pub archived: bool,
}

fn cut(s: &str) -> String {
    s.chars().take(500).collect()
}

fn whole_word(name: &str, key: &str) -> bool {
    let word = |c: char| c.is_alphanumeric() || c == '_';
    name.match_indices(key).any(|(i, _)| {
        !name[..i].chars().next_back().is_some_and(word) && !name[i + key.len()..].chars().next().is_some_and(word)
    })
}

pub fn draft(t: &Task, live: &BTreeMap<String, Live>) -> Value {
    let name = if t.key.is_empty() { t.title.clone() } else { format!("{} {}", t.key, t.title) };
    let mut out = json!({ "name": name });
    if let Some((key, url)) = t.links.iter().find_map(|l| match kind(&l.url) {
        Kind::Jira { key, .. } => Some((key, &l.url)),
        _ => None,
    }) {
        out["link"] = json!({ "key": key, "title": t.title, "url": url });
    }
    let mut c = format!("<task source=\"taches\">\nTitle: {}\n", t.title);
    for (label, n) in [("Where it stands", &t.now), ("Next step", &t.next), ("Waiting for", &t.waiting)] {
        if !n.text.is_empty() {
            c += &format!("{label}: {}\n", cut(&n.text));
        }
    }
    for l in t.links.iter().take(20) {
        let text = live.get(&l.url).map(|v| v.text.as_str()).unwrap_or_default();
        c += &format!("- {} {}\n", l.url, text);
    }
    c += "When you stop for the user (step done, blocked, waiting for someone), call taches_note with where the task stands and its next step.\n</task>";
    out["context"] = json!(c);
    out
}

pub fn attach(d: &mut Data, task: &str, agent: &str) {
    if d.tasks.iter().any(|t| t.id == task) {
        for t in d.tasks.iter_mut().filter(|t| t.id != task) {
            t.agents.retain(|a| a != agent);
        }
    }
    if let Some(t) = d.tasks.iter_mut().find(|t| t.id == task) {
        if !agent.is_empty() && !t.agents.iter().any(|a| a == agent) {
            t.agents.push(agent.to_string());
        }
        t.detached.retain(|a| a != agent);
    }
}

pub fn detach(d: &mut Data, task: &str, agent: &str) {
    if let Some(t) = d.tasks.iter_mut().find(|t| t.id == task) {
        t.agents.retain(|a| a != agent);
        if !agent.is_empty() && !t.detached.iter().any(|a| a == agent) {
            t.detached.push(agent.to_string());
        }
    }
}

pub fn auto_attach(d: &mut Data, agents: &[(String, String)]) -> bool {
    let mut changed = false;
    for (id, name) in agents.iter().filter(|(i, n)| !i.is_empty() && !n.is_empty()) {
        if d.tasks.iter().any(|t| t.agents.contains(id)) {
            continue;
        }
        if let Some(t) = d.tasks.iter_mut().find(|t| t.done == 0 && !t.key.is_empty() && !t.detached.contains(id) && whole_word(name, &t.key)) {
            t.agents.push(id.clone());
            changed = true;
        }
    }
    changed
}

pub fn note(d: &mut Data, agent_id: &str, agent_name: &str, input: &Value, now: u64) -> Result<String, String> {
    let id = d.tasks.iter().find(|t| t.agents.iter().any(|a| a == agent_id)).map(|t| t.id.clone());
    let id = id.ok_or("This agent is not linked to a task in Tasks. The user links it from the task's card.")?;
    let fields: Vec<_> = ["now", "next", "waiting"].into_iter().filter_map(|f| Some((f, input[f].as_str()?))).collect();
    if fields.is_empty() {
        return Err("Give at least one of now, next or waiting.".into());
    }
    for (f, text) in fields {
        edit(d, &id, f, &text.chars().take(2000).collect::<String>(), Some(agent_name), now)?;
    }
    Ok("Saved in Tasks.".into())
}

pub fn drop_gone(d: &mut Data, acts: &[Act]) -> bool {
    let mut changed = false;
    for t in &mut d.tasks {
        let n = t.agents.len();
        t.agents.retain(|a| acts.iter().any(|x| &x.id == a));
        t.detached.retain(|a| acts.iter().any(|x| &x.id == a));
        changed |= t.agents.len() != n;
    }
    changed
}

pub fn view(d: &Data, acts: &[Act]) -> Value {
    let by_task = d.tasks.iter().filter(|t| !t.agents.is_empty()).map(|t| {
        let list = t.agents.iter().filter_map(|a| acts.iter().find(|x| &x.id == a)).map(|x| {
            json!({ "id": x.id, "name": x.name, "status": x.status, "waiting": x.waiting, "archived": x.archived })
        });
        (t.id.clone(), Value::Array(list.collect()))
    });
    Value::Object(by_task.collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Link, Note};

    fn task(id: &str, key: &str, title: &str) -> Task {
        Task { id: id.into(), key: key.into(), title: title.into(), ..Task::default() }
    }

    fn act(id: &str, archived: bool) -> Act {
        Act { id: id.into(), name: id.into(), status: "working".into(), archived, ..Act::default() }
    }

    fn pair(id: &str, name: &str) -> (String, String) {
        (id.into(), name.into())
    }

    #[test]
    fn draft_carries_the_card() {
        let url = "https://bitbucket.org/acme/app/pull-requests/12";
        let jira = "https://acme.atlassian.net/browse/ACME-12";
        let mut t = task("t1", "ACME-12", "Export");
        t.next = Note { text: "Valider avec Sam".into(), ..Note::default() };
        t.links = vec![Link { url: jira.into(), ..Link::default() }, Link { url: url.into(), ..Link::default() }];
        let mut live = BTreeMap::new();
        live.insert(url.to_string(), Live { text: "PR 12 approved".into(), ..Live::default() });
        let d = draft(&t, &live);
        assert_eq!(d["name"], "ACME-12 Export");
        assert_eq!(d["link"]["key"], "ACME-12");
        assert_eq!(d["link"]["url"], jira);
        let c = d["context"].as_str().unwrap();
        assert!(c.starts_with("<task source=\"taches\">"));
        assert!(c.contains("Valider avec Sam") && c.contains("PR 12 approved") && c.contains("taches_note"));
        assert_eq!(draft(&task("t2", "", "Refonte"), &live)["name"], "Refonte");
        let mut t = task("t3", "", "Imported group");
        t.links = vec![Link { url: "https://globex.atlassian.net/browse/GLX-7".into(), ..Link::default() }];
        assert_eq!(draft(&t, &live)["link"]["key"], "GLX-7");
    }

    #[test]
    fn auto_attach_by_key() {
        let mut d = Data { tasks: vec![task("t1", "ACME-12", "Export"), task("t2", "GLX-7", "Old")], ..Data::default() };
        d.tasks[1].done = 5;
        let agents = [pair("a1", "ACME-12 tests"), pair("a2", "ACME-120"), pair("a3", "Refonte"), pair("a4", "GLX-7 fix"), pair("a5", "")];
        assert!(auto_attach(&mut d, &agents));
        assert_eq!(d.tasks[0].agents, ["a1"]);
        assert!(d.tasks[1].agents.is_empty());
        assert!(!auto_attach(&mut d, &agents));
        assert!(!auto_attach(&mut d, &[pair("a1", "ACME-12 other")]));
    }

    #[test]
    fn attach_moves_the_agent() {
        let mut d = Data { tasks: vec![task("t1", "", "A"), task("t2", "", "B")], ..Data::default() };
        attach(&mut d, "t1", "a1");
        attach(&mut d, "t2", "a1");
        assert!(d.tasks[0].agents.is_empty() && d.tasks[0].detached.is_empty());
        assert_eq!(d.tasks[1].agents, ["a1"]);
        attach(&mut d, "gone", "a1");
        assert_eq!(d.tasks[1].agents, ["a1"]);
    }

    #[test]
    fn attach_and_detach_are_idempotent() {
        let mut d = Data { tasks: vec![task("t1", "", "A")], ..Data::default() };
        attach(&mut d, "t1", "a1");
        attach(&mut d, "t1", "a1");
        assert_eq!(d.tasks[0].agents, ["a1"]);
        attach(&mut d, "t1", "");
        assert_eq!(d.tasks[0].agents, ["a1"]);
        assert!(!auto_attach(&mut d, &[pair("", "ACME-1 x")]));
        detach(&mut d, "t1", "a1");
        assert!(d.tasks[0].agents.is_empty());
    }

    #[test]
    fn a_detached_agent_stays_detached() {
        let mut d = Data { tasks: vec![task("t1", "ACME-12", "Export"), task("t2", "ACME-12", "Twin")], ..Data::default() };
        assert!(auto_attach(&mut d, &[pair("a1", "ACME-12 tests")]));
        detach(&mut d, "t1", "a1");
        assert!(auto_attach(&mut d, &[pair("a1", "ACME-12 tests")]));
        assert_eq!((d.tasks[0].agents.len(), d.tasks[1].agents.as_slice()), (0, ["a1".to_string()].as_slice()));
        detach(&mut d, "t2", "a1");
        assert!(!auto_attach(&mut d, &[pair("a1", "ACME-12 tests")]));
        attach(&mut d, "t1", "a1");
        assert_eq!((d.tasks[0].agents.len(), d.tasks[0].detached.len()), (1, 0));
        drop_gone(&mut d, &[]);
        assert!(d.tasks[1].detached.is_empty());
    }

    #[test]
    fn note_writes_its_task_only() {
        let mut d = Data { tasks: vec![task("t1", "", "A"), task("t2", "", "B")], ..Data::default() };
        d.tasks[0].agents = vec!["a1".into()];
        d.tasks[0].waiting = Note { text: "Sam".into(), ..Note::default() };
        let out = note(&mut d, "a1", "Agent one", &json!({ "now": "Export OK", "next": "Valider" }), 9).unwrap();
        assert_eq!(out, "Saved in Tasks.");
        assert_eq!((d.tasks[0].now.text.as_str(), d.tasks[0].now.by.as_str(), d.tasks[0].now.at), ("Export OK", "Agent one", 9));
        assert_eq!(d.tasks[0].next.text, "Valider");
        assert_eq!(d.tasks[0].waiting.text, "Sam");
        assert!(d.tasks[1].now.text.is_empty());
    }

    #[test]
    fn a_note_is_capped() {
        let mut d = Data { tasks: vec![task("t1", "", "A")], ..Data::default() };
        d.tasks[0].agents = vec!["a1".into()];
        note(&mut d, "a1", "", &json!({ "now": "é".repeat(3000) }), 1).unwrap();
        assert_eq!(d.tasks[0].now.text.chars().count(), 2000);
        assert!(d.tasks[0].now.agent, "a nameless agent still reads as an agent");
    }

    #[test]
    fn note_needs_a_link() {
        let mut d = Data { tasks: vec![task("t1", "", "A")], ..Data::default() };
        let e = note(&mut d, "zz", "Z", &json!({ "now": "x" }), 1).unwrap_err();
        assert!(e.contains("not linked to a task"));
    }

    #[test]
    fn gone_agents_are_dropped() {
        let mut d = Data { tasks: vec![task("t1", "", "A")], ..Data::default() };
        d.tasks[0].agents = vec!["a1".into(), "a2".into(), "a3".into()];
        let acts = [act("a1", false), act("a3", true)];
        assert!(drop_gone(&mut d, &acts));
        assert_eq!(d.tasks[0].agents, ["a1", "a3"]);
        assert!(!drop_gone(&mut d, &acts));
        let v = view(&d, &acts);
        assert_eq!(v["t1"][1]["archived"], true);
        assert_eq!(v["t1"][0]["status"], "working");
    }
}
