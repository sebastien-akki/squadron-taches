mod agents;
mod chrome;
mod live;
mod model;

use serde_json::{Value, json};
use squadron_extension_api::{Account, Agent, Extension, host, squadron_extension};
use std::collections::BTreeMap;
use std::time::{SystemTime, UNIX_EPOCH};

struct Taches;

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

fn post(msg: &Value) {
    host::panel_post("page", &msg.to_string());
}

fn acts() -> Option<Vec<agents::Act>> {
    let all = host::all_agents().ok()?;
    let act = |a: squadron_extension_api::bindings::squadron::api::types::AgentActivity| agents::Act {
        id: a.id,
        name: a.name,
        status: a.status,
        waiting: a.waiting,
        archived: a.archived,
    };
    Some(all.into_iter().map(act).collect())
}

fn drafts() -> BTreeMap<String, String> {
    host::state_get("drafts").and_then(|r| serde_json::from_str(&r).ok()).unwrap_or_default()
}

fn set_drafts(m: &BTreeMap<String, String>) {
    host::state_set("drafts", Some(&serde_json::to_string(m).unwrap_or_default()));
}

fn state_message(d: &model::Data, acts: &[agents::Act]) -> Value {
    let lang = host::state_get("lang").unwrap_or_else(|| "en".into());
    let live_agents: Vec<_> = acts.iter().filter(|a| !a.archived).map(|a| json!({ "id": a.id, "name": a.name })).collect();
    let projects: Vec<_> = host::project_tabs().unwrap_or_default().iter().map(|p| json!({ "dir": p.dir, "name": p.name })).collect();
    let mut m = json!({
        "type": "state", "tasks": d.tasks, "follows": d.follows, "lang": lang, "live": d.live,
        "agents": agents::view(d, acts), "live_agents": live_agents, "projects": projects,
    });
    m.as_object_mut().into_iter().for_each(|o| o.extend(chrome::fields().as_object().cloned().unwrap_or_default()));
    m
}

fn apply(m: &Value, d: &mut model::Data) -> Option<(String, String)> {
    let s = |k: &str| m[k].as_str().unwrap_or_default();
    let id = s("id");
    let t = now();
    match s("type") {
        "add" => {
            let q = model::quick(s("text"));
            let key = q.key.clone();
            let id = model::add(d, q, t);
            return (!id.is_empty() && !key.is_empty()).then_some((id, key));
        }
        "edit" => {
            let _ = model::edit(d, id, s("field"), s("text"), None, t);
        }
        "delete" => {
            model::delete(d, id);
            let mut m = drafts();
            m.retain(|_, task| task != id);
            set_drafts(&m);
        }
        "client.rename" => model::rename_client(d, s("from"), s("to")),
        "client.delete" => model::delete_client(d, s("client")),
        "move" => model::move_to(d, id, m["index"].as_u64().unwrap_or(0) as usize),
        "done" => model::finish(d, id, m["done"].as_bool().unwrap_or(false), t),
        "link.add" => model::link_add(d, id, s("url"), s("title")),
        "link.rename" => model::link_rename(d, id, s("url"), s("title")),
        "link.remove" => model::link_remove(d, id, s("url")),
        "follow.add" => model::follow_add(d, s("client"), s("url"), s("title"), t),
        "follow.edit" => model::follow_edit(d, id, s("client"), s("title")),
        "follow.remove" => model::follow_remove(d, id),
        "open" => live::mark_seen(d, id, t),
        "agent.link" => agents::attach(d, id, s("agent")),
        "agent.unlink" => agents::detach(d, id, s("agent")),
        "agent.show" => {
            let _ = host::show_agent(s("agent"));
        }
        "agent.new" => new_agent(d, id),
        "chrome" => chrome::rescan(d),
        "classify" => {
            let work = m["work"].as_bool().unwrap_or(false);
            post(&chrome::reply(id, work, &chrome::classify(d, id, work, t), live::fr()));
        }
        "account" => {
            let (account, values) = live::account_form(s("site"), s("account"));
            let _ = host::open_account(account.as_deref(), &values);
        }
        _ => {}
    }
    None
}

fn show_then<D>(d: &mut D, show: impl Fn(&mut D), slow: impl FnOnce(&mut D)) {
    show(d);
    slow(d);
    show(d);
}

fn new_agent(d: &model::Data, id: &str) {
    let Some(t) = d.tasks.iter().find(|t| t.id == id) else { return };
    let err = if t.project.is_empty() {
        Some("Choose a project for this task first.".to_string())
    } else {
        match host::open_new_agent_in(&t.project, &agents::draft(t, &d.live).to_string()) {
            Ok(draft) => {
                let mut m = drafts();
                m.insert(draft, id.to_string());
                set_drafts(&m);
                None
            }
            Err(e) => Some(e),
        }
    };
    if let Some(text) = err {
        post(&json!({ "type": "error", "text": text }));
    }
}

fn finish(d: &mut model::Data) {
    let acts = acts();
    model::save(d);
    push_waiting(d);
    if host::state_get("page").is_some() {
        post(&state_message(d, &acts.unwrap_or_default()));
    }
}

fn push_waiting(d: &model::Data) {
    let (n, detail) = live::waiting(d);
    let _ = host::set_waiting("page", n, (n > 0).then_some(detail.as_str()), None);
}

impl Extension for Taches {
    fn on_event(name: String, agent: Option<Agent>, data: String) {
        match name.as_str() {
            "started" => {
                host::set_timer(300);
                push_waiting(&model::load());
            }
            "accounts.changed" => {
                let mut d = model::load();
                live::refresh(&mut d);
                finish(&mut d);
            }
            "panel.message" => {
                let data: Value = serde_json::from_str(&data).unwrap_or_default();
                let m = &data["message"];
                let mut d = model::load();
                if m["type"] == "ready" {
                    let lang = if m["lang"].as_str().is_some_and(|l| l.starts_with("fr")) { "fr" } else { "en" };
                    host::state_set("lang", Some(lang));
                    host::state_set("page", Some("1"));
                    show_then(&mut d, finish, |d| {
                        live::refresh(d);
                        chrome::rescan(d);
                        let known: Vec<_> = acts().unwrap_or_default().into_iter().filter(|a| !a.archived).map(|a| (a.id, a.name)).collect();
                        agents::auto_attach(d, &known);
                    });
                } else if let Some((id, key)) = apply(m, &mut d) {
                    show_then(&mut d, finish, |d| live::lookup(d, &id, &key));
                } else {
                    finish(&mut d);
                }
            }
            "new-agent.started" | "new-agent.closed" => {
                let draft = serde_json::from_str::<Value>(&data).ok().and_then(|v| v["draft"].as_str().map(String::from));
                let mut m = drafts();
                if let Some(task) = draft.and_then(|id| m.remove(&id)) {
                    let mut d = model::load();
                    if let (true, Some(a)) = (name == "new-agent.started", &agent) {
                        agents::attach(&mut d, &task, &a.id);
                    }
                    set_drafts(&m);
                    finish(&mut d);
                }
            }
            "agent.started" | "agent.status" => {
                let a: agents::Act = serde_json::from_str(&data).unwrap_or_default();
                let mut d = model::load();
                if agents::auto_attach(&mut d, &[(a.id, a.name)]) {
                    finish(&mut d);
                }
            }
            "panel.closed" => {
                if serde_json::from_str::<Value>(&data).is_ok_and(|v| v["panel"] == "page") {
                    host::state_set("page", None);
                }
            }
            "timer" => {
                host::set_timer(300);
                let mut d = model::load();
                live::refresh(&mut d);
                if let Some(a) = acts() {
                    agents::drop_gone(&mut d, &a);
                }
                finish(&mut d);
            }
            _ => {}
        }
    }

    fn call_tool(name: String, input: String, agent: Option<Agent>) -> Result<String, String> {
        if name != "note" {
            return Err(format!("unknown tool {name}"));
        }
        let agent = agent.ok_or("This tool needs an agent.")?;
        let input: Value = serde_json::from_str(&input).unwrap_or_default();
        let mut d = model::load();
        let out = agents::note(&mut d, &agent.id, &agent.name, &input, now())?;
        finish(&mut d);
        Ok(out)
    }

    fn check_account(a: Account) -> Result<String, String> {
        live::check(a)
    }
}

squadron_extension!(Taches);

#[cfg(test)]
mod tests {
    #[test]
    fn the_page_gets_the_saved_state_before_the_network() {
        let mut log = vec![];
        super::show_then(&mut log, |l: &mut Vec<&str>| l.push("post"), |l| l.push("network"));
        assert_eq!(log, ["post", "network", "post"]);
    }
}
