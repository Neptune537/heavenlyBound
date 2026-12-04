use leptos::html::{Input, Select};
use leptos::prelude::*;
use serde_json::Value;

use crate::session::{self, AgentView, OfficeData, UiHooks};

const TEAM_ORDER: [&str; 5] = [
    "Command & Oversight",
    "Command & Field Operations",
    "Executive & Consensus",
    "Executive & Marketing",
    "Strategy & Trading",
];

fn status_color(status: &str) -> &'static str {
    match status {
        "working" => "#00ff9d",
        "waiting" => "#feca57",
        "offline" => "#94a3b8",
        _ => "#6ce9ff",
    }
}

fn phase_color(phase: &str) -> &'static str {
    match phase {
        "working_at_computer" => "#00ff9d",
        "inspecting_site" => "#feca57",
        "task_complete" => "#34d399",
        _ => "#6ce9ff",
    }
}

#[component]
pub fn OfficeApp() -> impl IntoView {
    let data = RwSignal::new(OfficeData::default());
    let base = RwSignal::new(String::new());
    let selected = RwSignal::new("triton".to_string());
    let tab = RwSignal::new("tab-workforce".to_string());
    let notice = RwSignal::new(String::new());
    let syncing = RwSignal::new(false);
    let embed = RwSignal::new(false);
    let rev = RwSignal::new(0u32);
    let hooks = UiHooks {
        data,
        base,
        selected,
        tab,
        notice,
        syncing,
        embed,
        rev,
    };
    session::bind(hooks);
    leptos::task::spawn_local(async move {
        session::refresh_all().await;
        session::connect_stream();
        loop {
            gloo_timers::future::TimeoutFuture::new(5_000).await;
            session::refresh_all().await;
        }
    });
    leptos::task::spawn_local(async move {
        loop {
            gloo_timers::future::TimeoutFuture::new(100).await;
            let now = web_sys::window()
                .and_then(|w| w.performance())
                .map(|p| p.now())
                .unwrap_or(0.0);
            session::tick_patrol(now, js_sys::Date::now(), Default::default(), false);
        }
    });

    let agents = Memo::new(move |_| {
        rev.get();
        data.get();
        session::agents()
    });

    view! {
        <div style="display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:6px;margin-bottom:10px">
            <div style="display:flex;flex-wrap:wrap;gap:5px">
                <TabButton hooks tab_id="tab-workforce" label=Signal::derive(move || format!("👥 Workforce & Dispatch ({})", agents.get().len())) />
                <TabButton hooks tab_id="tab-herdr" label=Signal::derive(move || {
                    let seq = data.get().herdr.get("board_head_seq").and_then(Value::as_u64).unwrap_or(0);
                    format!("🦅 Herdr M:N Pool ({seq})")
                }) />
                <TabButton hooks tab_id="tab-blackboard" label=Signal::derive(move || {
                    let n = data.get().blackboard.as_array().map(|v| v.len()).unwrap_or(0);
                    format!("📋 Swarm Blackboard ({n})")
                }) />
                <TabButton hooks tab_id="tab-cluster" label=Signal::derive(|| "📡 Cluster, Radio & Logs".to_string()) />
                <TabButton hooks tab_id="tab-endpoints" label=Signal::derive(|| "🔗 Endpoints & Full Office".to_string()) />
            </div>
            <button
                type="button"
                style="background:#0d2238;border:1px solid #43d4e5;border-radius:6px;padding:5px 10px;color:#6ce9ff;font-size:11px;font-weight:700;cursor:pointer"
                on:click=move |_| { leptos::task::spawn_local(session::refresh_all()); }
            >
                {move || if syncing.get() { "Syncing…".to_string() } else { "↻ Refresh Live State".to_string() }}
            </button>
        </div>
        {move || {
            let note = notice.get();
            let err = data.get().error;
            let online = data.get().online;
            if !note.is_empty() {
                Some(view! { <div style="margin-bottom:8px;padding:5px 9px;border-radius:6px;background:rgba(0,255,157,0.1);border:1px solid rgba(0,255,157,0.35);color:#86efac;font-size:11px">{note}</div> })
            } else if !online && !err.is_empty() {
                Some(view! { <div style="margin-bottom:8px;padding:5px 9px;border-radius:6px;background:rgba(248,113,113,0.1);border:1px solid rgba(248,113,113,0.35);color:#fca5a5;font-size:11px">{err}</div> })
            } else {
                None
            }
        }}
        {move || match tab.get().as_str() {
            "tab-herdr" => view! { <HerdrTab hooks agents /> }.into_any(),
            "tab-blackboard" => view! { <BlackboardTab hooks agents /> }.into_any(),
            "tab-cluster" => view! { <ClusterTab hooks /> }.into_any(),
            "tab-endpoints" => view! { <EndpointsTab hooks /> }.into_any(),
            _ => view! { <WorkforceTab hooks agents /> }.into_any(),
        }}
    }
}

#[component]
fn TabButton(hooks: UiHooks, tab_id: &'static str, label: Signal<String>) -> impl IntoView {
    let active = Signal::derive(move || hooks.tab.get() == tab_id);
    view! {
        <button
            type="button"
            style=move || {
                let on = active.get();
                let bg = if on { "#12364d" } else { "#081526" };
                let border = if on { "#00f2fe" } else { "#1a3c5a" };
                let color = if on { "#fff" } else { "#8ecae6" };
                format!("background:{bg};border:1px solid {border};border-radius:6px;padding:6px 10px;color:{color};font-weight:700;font-size:11px;cursor:pointer")
            }
            on:click=move |_| hooks.tab.set(tab_id.into())
        >
            {move || label.get()}
        </button>
    }
}

#[component]
fn WorkforceTab(hooks: UiHooks, agents: Memo<Vec<AgentView>>) -> impl IntoView {
    view! {
        <div style="display:flex;flex-wrap:wrap;gap:10px;align-items:stretch">
            <OrgList hooks agents />
            <div style="flex:2 1 380px;min-width:280px">
                <FloorPlan hooks agents />
            </div>
        </div>
        <AgentDetail hooks agents />
        <PatrolPanel hooks agents />
    }
}

#[component]
fn OrgList(hooks: UiHooks, agents: Memo<Vec<AgentView>>) -> impl IntoView {
    view! {
        <div style="flex:1 1 240px;max-height:350px;overflow:auto;background:#050c17;border:1px solid #1a3c5a;border-radius:10px;padding:8px">
            {move || {
                let list = agents.get();
                let sel = hooks.selected.get();
                let mut teams: Vec<String> = TEAM_ORDER.iter().map(|t| (*t).to_string()).collect();
                for agent in &list {
                    if !teams.iter().any(|t| t == &agent.team) {
                        teams.push(agent.team.clone());
                    }
                }
                teams.into_iter().filter_map(|team| {
                    let mut members: Vec<AgentView> = list.iter().filter(|a| a.team == team).cloned().collect();
                    if members.is_empty() { return None; }
                    members.sort_by_key(|a| std::cmp::Reverse(a.is_leader));
                    let count = members.len();
                    let rows = members.into_iter().map(|agent| {
                        let is_sel = agent.id == sel;
                        let bg = if is_sel { "rgba(0,242,254,0.14)" } else { "#0a1626" };
                        let border = if is_sel { "#00f2fe" } else { "#16314c" };
                        let star = if agent.is_leader && !agent.name.contains('★') && !agent.name.contains('⚜') { " ★" } else { "" };
                        let color = status_color(&agent.status);
                        let id = agent.id;
                        view! {
                            <button type="button" on:click=move |_| hooks.selected.set(id.into()) style=format!("width:100%;text-align:left;background:{bg};border:1px solid {border};border-radius:7px;padding:6px 8px;color:#e2f3ff;cursor:pointer;display:flex;align-items:center;gap:7px")>
                                <span style=format!("width:24px;height:24px;border-radius:6px;background:#06101c;border:1.5px solid {};display:flex;align-items:center;justify-content:center;font-size:13px;flex-shrink:0", agent.color)>{agent.avatar.clone()}</span>
                                <span style="min-width:0;flex:1">
                                    <span style="display:flex;justify-content:space-between;align-items:center;gap:4px">
                                        <span style="font-weight:800;font-size:11px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis">{format!("{}{star}", agent.name)}</span>
                                        <span style=format!("font-size:9px;font-weight:800;color:{color};text-transform:uppercase;flex-shrink:0")>{format!("● {}", agent.status)}</span>
                                    </span>
                                    <span style="display:block;font-size:9.5px;color:#8ba4be;white-space:nowrap;overflow:hidden;text-overflow:ellipsis">{agent.role.clone()}</span>
                                </span>
                            </button>
                        }
                    }).collect_view();
                    Some(view! {
                        <div style="margin-bottom:8px">
                            <div style="display:flex;justify-content:space-between;font-size:9.5px;font-weight:800;letter-spacing:0.05em;text-transform:uppercase;color:#6ce9ff;padding:2px 2px 4px">
                                <span>{format!("▾ {team}")}</span>
                                <span style="color:#8ba4be">{count}</span>
                            </div>
                            <div style="display:flex;flex-direction:column;gap:4px">{rows}</div>
                        </div>
                    })
                }).collect_view()
            }}
        </div>
    }
}

#[component]
fn FloorPlan(hooks: UiHooks, agents: Memo<Vec<AgentView>>) -> impl IntoView {
    view! {
        <div style="background:#050c17;border:1px solid #1a3c5a;border-radius:10px;padding:10px;display:flex;flex-direction:column;gap:6px">
            <div style="display:flex;justify-content:space-between;align-items:center;font-size:10.5px;color:#8ba4be">
                <span style="font-weight:800;color:#6ce9ff">"🧊 Kuroshio Boardroom 3D Wing Map (Click Agent to Inspect & Dispatch)"</span>
                <span>"x ∈ [-15, 15] · z ∈ [-44, -12]"</span>
            </div>
            <div style="position:relative;width:100%;height:310px;background:radial-gradient(circle at 50% 55%,rgba(14,45,72,0.45),#030912);border:1px solid #1f4b6e;border-radius:8px;overflow:hidden">
                <div style="position:absolute;left:0;top:0;width:36.67%;height:28.12%;border-right:1px dashed #255a74;border-bottom:1px dashed #255a74;background:rgba(6,182,212,0.06);padding:4px 6px;box-sizing:border-box">
                    <div style="font-size:9px;font-weight:800;color:#6ce9ff">"MEETING ROOM"</div>
                    <div style="font-size:8.5px;color:#8ba4be">"📡 Sonar Radar · 🎮 Studio Portal"</div>
                </div>
                <div style="position:absolute;left:36.67%;top:0;width:26.66%;height:28.12%;border-right:1px dashed #255a74;border-bottom:1px dashed #255a74;background:rgba(56,189,248,0.05);padding:4px 6px;box-sizing:border-box;text-align:center">
                    <div style="font-size:9px;font-weight:800;color:#93c5fd">"COMMAND & GATE"</div>
                    <div style="font-size:8.5px;color:#8ba4be">"🗺️ Map Table · Dungeon"</div>
                </div>
                <div style="position:absolute;left:63.33%;top:0;width:36.67%;height:28.12%;border-bottom:1px dashed #255a74;background:rgba(168,85,247,0.05);padding:4px 6px;box-sizing:border-box;text-align:right">
                    <div style="font-size:9px;font-weight:800;color:#c084fc">"ARCADE BAY"</div>
                    <div style="font-size:8.5px;color:#8ba4be">"🕹️ East Cabinets"</div>
                </div>
                <div style="position:absolute;left:0;top:28.12%;width:36.67%;height:71.88%;border-right:1px solid #267386;background:rgba(56,189,248,0.05);padding:5px 6px;box-sizing:border-box">
                    <div style="font-size:9px;font-weight:800;color:#38bdf8">"WEST WING · EXEC & MARKETING"</div>
                    <div style="position:absolute;left:6px;bottom:5px;right:6px;padding:3px 5px;border-radius:5px;border:1px dashed #a855f7;background:rgba(168,85,247,0.1);font-size:8.5px;color:#e9d5ff;text-align:center">"📻 Seven Daughters 24/7 Siren Radio DJ Booth"</div>
                </div>
                <div style="position:absolute;left:36.67%;top:28.12%;width:26.66%;height:71.88%;border-right:1px solid #267386;background:rgba(15,23,42,0.28);padding:5px 6px;box-sizing:border-box;text-align:center">
                    <div style="font-size:9px;font-weight:800;color:#feca57">"CENTRAL ATRIUM"</div>
                    <div style="font-size:8.5px;color:#93c5fd;margin-top:2px">"🌐 Nautilus Globe"</div>
                    <div style="position:absolute;left:6px;bottom:5px;right:6px;font-size:8.5px;color:#fde68a">"🦅 Tyler Gate Entrance"</div>
                </div>
                <div style="position:absolute;left:63.33%;top:28.12%;width:36.67%;height:71.88%;background:rgba(192,132,252,0.05);padding:5px 6px;box-sizing:border-box;text-align:right">
                    <div style="font-size:9px;font-weight:800;color:#c084fc">"EAST WING · TRADING & LOUNGE"</div>
                    <div style="font-size:8.5px;color:#86efac;margin-top:2px">"🔒 Coral Escrow · 🎲 Game Table"</div>
                    <div style="position:absolute;left:6px;bottom:5px;right:6px;padding:3px 5px;border-radius:5px;border:1px dashed #14b8a6;background:rgba(20,184,166,0.1);font-size:8.5px;color:#99f6e4;text-align:center">"🛋️ Break Lounge & Ping-Pong"</div>
                </div>
                {move || {
                    let sel = hooks.selected.get();
                    agents.get().into_iter().map(|agent| {
                        let is_sel = agent.id == sel;
                        let left = ((agent.x + 15.0) / 30.0 * 100.0).clamp(4.0, 96.0);
                        let top = ((agent.z + 44.0) / 32.0 * 100.0).clamp(5.0, 95.0);
                        let color = status_color(&agent.status);
                        let bg = if is_sel { "#0c2d45" } else { "rgba(6,15,28,0.92)" };
                        let border = if is_sel { "#00f2fe" } else { color };
                        let shadow = if is_sel { "0 0 10px rgba(0,242,254,0.55)" } else { "0 2px 6px rgba(0,0,0,0.65)" };
                        let z = if is_sel { 5 } else { 3 };
                        let id = agent.id;
                        let title = format!("{} · {}", agent.name, agent.landmark);
                        view! {
                            <button type="button" title=title on:click=move |_| hooks.selected.set(id.into()) style=format!("position:absolute;left:{left:.2}%;top:{top:.2}%;transform:translate(-50%,-50%);background:{bg};border:1.5px solid {border};border-radius:999px;padding:2px 6px;color:#f1f5f9;cursor:pointer;display:flex;align-items:center;gap:3px;font-size:10px;font-weight:800;white-space:nowrap;box-shadow:{shadow};z-index:{z}")>
                                <span>{agent.avatar.clone()}</span>
                                <span>{agent.name.clone()}</span>
                            </button>
                        }
                    }).collect_view()
                }}
            </div>
        </div>
    }
}

#[component]
fn AgentDetail(hooks: UiHooks, agents: Memo<Vec<AgentView>>) -> impl IntoView {
    let draft = NodeRef::<Input>::new();
    view! {
        {move || {
            let sel = hooks.selected.get();
            agents.get().into_iter().find(|a| a.id == sel).map(|agent| {
                let quick = ["Status report", "Audit cluster", "What song is playing on the radio right now?"];
                let quick_row = quick.into_iter().map(|text| {
                    let label = if text.starts_with("What song") { "Radio track" } else { text };
                    let id = agent.id;
                    view! {
                        <button type="button" style="background:#0d2238;border:1px solid #1a3c5a;border-radius:6px;padding:6px 9px;color:#9bdfff;font-size:11px;cursor:pointer" on:click=move |_| send_directive(hooks, id, text)>
                            {label}
                        </button>
                    }
                }).collect_view();
                let id = agent.id;
                let placeholder = format!("Send live directive to {}…", agent.name);
                view! {
                    <div style="background:#071424;border:1px solid #267386;border-radius:10px;padding:12px;margin-top:10px">
                        <div style="font-size:14px;font-weight:800;color:#6ce9ff">{format!("{} {} — {}", agent.avatar, agent.name, agent.role)}</div>
                        <div style="font-size:11px;color:#8ba4be">{format!("Team: {} · Station: {} · Node: {} · Thread: {} ({} slices)", agent.team, agent.zone, agent.node, agent.thread_state, agent.slices)}</div>
                        <div style="display:flex;gap:6px;flex-wrap:wrap;margin:8px 0">
                            <input node_ref=draft type="text" prop:placeholder=placeholder style="flex:1;min-width:220px;background:#040a14;border:1px solid #255a74;border-radius:6px;padding:7px 10px;color:#fff;font-size:12px" />
                            <button type="button" style="background:#00c48c;border:0;border-radius:6px;padding:7px 14px;color:#021018;font-weight:800;cursor:pointer;font-size:12px" on:click=move |_| {
                                let text = draft.get().map(|el| el.value()).unwrap_or_default();
                                if text.trim().is_empty() { return; }
                                if let Some(el) = draft.get() { el.set_value(""); }
                                send_directive(hooks, id, text);
                            }>"Send Directive"</button>
                            {quick_row}
                        </div>
                        <div style="font-size:11px;color:#a0b8d0;background:#040b16;border:1px solid #152c44;border-radius:6px;padding:8px;line-height:1.45">
                            <div><b style="color:#6ce9ff">"Activity: "</b>{agent.activity.clone()}</div>
                            <div><b style="color:#feca57">"Last Directive: "</b>{if agent.last_directive.is_empty() { "None yet".to_string() } else { agent.last_directive.clone() }}</div>
                            <div style="margin-top:4px"><b style="color:#00ff9d">"Latest Reply: "</b>{if agent.last_reply.is_empty() { "No reply yet".to_string() } else { agent.last_reply.clone() }}</div>
                        </div>
                    </div>
                }
            })
        }}
    }
}

fn send_directive(hooks: UiHooks, id: &'static str, text: impl Into<String>) {
    let text = text.into();
    hooks.selected.set(id.into());
    leptos::task::spawn_local(async move {
        match session::post_action("/api/dispatch", serde_json::json!({
            "target_id": id,
            "directive": text,
            "sender": "Operator"
        })).await {
            Ok(value) => {
                let seq = value.get("herdr_board_seq").and_then(Value::as_u64);
                session::set_notice(match seq {
                    Some(n) => format!("Dispatched to {id} (board #{n})"),
                    None => format!("Dispatched to {id}"),
                });
            }
            Err(err) => session::set_notice(format!("Action error: {}", err.message)),
        }
    });
}

#[component]
fn PatrolPanel(hooks: UiHooks, agents: Memo<Vec<AgentView>>) -> impl IntoView {
    view! {
        <div style="background:#071424;border:1px solid #1f4b6e;border-radius:10px;padding:10px;margin-top:10px">
            <div style="display:flex;flex-wrap:wrap;justify-content:space-between;align-items:center;gap:6px;margin-bottom:6px">
                <span style="font-size:11.5px;font-weight:800;color:#00ff9d">"🎮 Autonomous Game Patrol & Desk Computer API Ops"</span>
                <div style="display:flex;gap:6px">
                    <button type="button" style=move || {
                        let on = session::patrol_enabled();
                        let _ = hooks.rev.get();
                        let bg = if on { "#064e3b" } else { "#2b1116" };
                        let border = if on { "#00ff9d" } else { "#f87171" };
                        format!("background:{bg};border:1px solid {border};border-radius:5px;padding:4px 9px;color:#fff;font-size:10.5px;font-weight:700;cursor:pointer")
                    } on:click=move |_| session::toggle_patrol()>
                        {move || { let _ = hooks.rev.get(); if session::patrol_enabled() { "⏸ Pause Game Patrol" } else { "▶ Resume Game Patrol" } }}
                    </button>
                    <button type="button" style="background:#0d2238;border:1px solid #feca57;border-radius:5px;padding:4px 9px;color:#feca57;font-size:10.5px;font-weight:700;cursor:pointer" on:click=move |_| session::audit_now(&hooks.selected.get())>
                        "⚡ Dispatch Immediate Game Audit"
                    </button>
                </div>
            </div>
            <div style="display:grid;grid-template-columns:repeat(auto-fit,minmax(270px,1fr));gap:8px">
                <div style="max-height:130px;overflow:auto;background:#040b16;border:1px solid #152c44;border-radius:6px">
                    {move || agents.get().into_iter().map(|agent| {
                        let color = phase_color(agent.patrol_phase);
                        let badge = if agent.last_api_key == "OPENAI_API_KEY" { "OAI" } else { "GEM" };
                        view! {
                            <div style="display:flex;justify-content:space-between;align-items:center;gap:6px;padding:3px 6px;border-bottom:1px solid #12263c;font-size:10px">
                                <span style="font-weight:700;color:#fff">{format!("{} {}", agent.avatar, agent.name)}</span>
                                <span style=format!("color:{color};font-weight:800")>{agent.patrol_phase}</span>
                                <span style="color:#93c5fd">{agent.landmark.clone()}</span>
                                <span style="color:#feca57;font-family:monospace">{format!("[{badge} · {}]", agent.tasks_completed)}</span>
                            </div>
                        }
                    }).collect_view()}
                </div>
                <div style="max-height:130px;overflow:auto;background:#040b16;border:1px solid #152c44;border-radius:6px">
                    {move || {
                        let _ = hooks.rev.get();
                        let rows = session::history();
                        if rows.is_empty() {
                            view! { <div style="padding:6px;color:#8ba4be;font-size:10px">"Agents are roaming the game world to log findings…"</div> }.into_any()
                        } else {
                            rows.into_iter().take(5).map(|op| {
                                let reply: String = op.reply.chars().take(140).collect();
                                view! {
                                    <div style="padding:4px 6px;border-bottom:1px solid #12263c;font-size:10px;color:#cbd5e1">
                                        <b style="color:#00ff9d">{op.agent_id}</b>" @ "<b>{op.zone_label}</b>{format!(" [{}]: {reply}", if op.model_used.is_empty() { op.api_key_used } else { op.model_used })}
                                    </div>
                                }
                            }).collect_view().into_any()
                        }
                    }}
                </div>
            </div>
        </div>
    }
}

#[component]
fn HerdrTab(hooks: UiHooks, agents: Memo<Vec<AgentView>>) -> impl IntoView {
    let goal = NodeRef::<Input>::new();
    let msg_to = NodeRef::<Select>::new();
    let msg_tool = NodeRef::<Select>::new();
    let msg = NodeRef::<Input>::new();
    let parent = NodeRef::<Select>::new();
    let role = NodeRef::<Input>::new();
    let directive = NodeRef::<Input>::new();
    let count = NodeRef::<Input>::new();
    view! {
        {move || {
            let herdr = hooks.data.get().herdr;
            let counts = herdr.get("counts").cloned().unwrap_or(Value::Null);
            let overseer = herdr.get("overseer").cloned().unwrap_or(Value::Null);
            let lockdown = overseer.get("tyler_lockdown").and_then(Value::as_bool).unwrap_or(false);
            let keys = herdr.get("ai_keys").cloned().unwrap_or(Value::Null);
            let gem = keys.get("gemini_api_key_ready").and_then(Value::as_bool).unwrap_or(false);
            let oai = keys.get("openai_api_key_ready").and_then(Value::as_bool).unwrap_or(false);
            let runtime = herdr.get("runtime").and_then(Value::as_str).unwrap_or("Disconnected");
            let threads_n = herdr.get("total_agent_threads").and_then(Value::as_u64).unwrap_or(0);
            let parked = counts.get("parked").and_then(Value::as_u64).unwrap_or(0);
            let running = counts.get("running_slice").and_then(Value::as_u64).unwrap_or(0);
            let slices = herdr.get("total_slices_executed").and_then(Value::as_u64).unwrap_or(0);
            let checks = overseer.get("gate_checks_passed").and_then(Value::as_u64).unwrap_or(0);
            let board = herdr.get("board_messages").and_then(Value::as_array).cloned().unwrap_or_default();
            let threads = herdr.get("threads").and_then(Value::as_array).cloned().unwrap_or_default();
            let options = agents.get();
            view! {
                <div>
                    <div style="display:flex;flex-wrap:wrap;gap:8px;margin-bottom:10px;font-size:11px">
                        <div style="background:#0b192a;border:1px solid #1a3c5a;border-radius:7px;padding:6px 10px">"Runtime: "<b style="color:#6ce9ff">{runtime.to_string()}</b></div>
                        <div style="background:#0b192a;border:1px solid #1a3c5a;border-radius:7px;padding:6px 10px">{format!("Threads: {threads_n} (Parked {parked} / Run {running})")}</div>
                        <div style="background:#0b192a;border:1px solid #1a3c5a;border-radius:7px;padding:6px 10px">"Slices: "<b style="color:#00ff9d">{slices}</b></div>
                        <div style="background:#0b192a;border:1px solid #1a3c5a;border-radius:7px;padding:6px 10px">"Tyler Gate: "<b style=format!("color:{}", if lockdown { "#f87171" } else { "#00ff9d" })>{if lockdown { "LOCKED" } else { "OPEN" }}</b>{format!(" (Checks: {checks})")}</div>
                        <div style="background:#0b192a;border:1px solid #1a3c5a;border-radius:7px;padding:6px 10px">
                            <b style=format!("color:{}", if gem { "#00ff9d" } else { "#feca57" })>{if gem { "Gemini READY" } else { "Gemini WAIT" }}</b>
                            " · "
                            <b style=format!("color:{}", if oai { "#00ff9d" } else { "#feca57" })>{if oai { "OpenAI READY" } else { "OpenAI WAIT" }}</b>
                        </div>
                    </div>
                    <div style="display:flex;flex-wrap:wrap;gap:6px;margin-bottom:10px">
                        <button type="button" style="background:#0d2238;border:1px solid #00ff9d;border-radius:6px;padding:5px 10px;color:#00ff9d;font-weight:700;font-size:11px;cursor:pointer" on:click=|_| tyler("health_sweep", false)>"🦅 Run Health Sweep"</button>
                        <button type="button" style="background:#0d2238;border:1px solid #6ce9ff;border-radius:6px;padding:5px 10px;color:#6ce9ff;font-weight:700;font-size:11px;cursor:pointer" on:click=|_| tyler("reap_subagents", false)>"🧹 Reap Subagents"</button>
                        <button type="button" style="background:#0d2238;border:1px solid #feca57;border-radius:6px;padding:5px 10px;color:#feca57;font-weight:700;font-size:11px;cursor:pointer" on:click=move |_| tyler(if lockdown { "unlock" } else { "lock" }, true)>{if lockdown { "🔓 Unlock Tyler Gate" } else { "🔒 Lock Tyler Gate" }}</button>
                    </div>
                    <div style="display:grid;grid-template-columns:repeat(auto-fit,minmax(300px,1fr));gap:10px;margin-bottom:10px">
                        <div style="background:#071424;border:1px solid #1a3c5a;border-radius:8px;padding:10px">
                            <div style="font-size:11px;font-weight:800;color:#6ce9ff;margin-bottom:6px">"🦅 Scuttle Multi-Agent Orchestrator"</div>
                            <div style="display:flex;gap:6px">
                                <input node_ref=goal type="text" placeholder="Mission goal for Scuttle…" style="flex:1;background:#040a14;border:1px solid #255a74;border-radius:6px;padding:6px 8px;color:#fff;font-size:11px" />
                                <button type="button" style="background:#43d4e5;border:0;border-radius:6px;padding:6px 10px;color:#021018;font-weight:800;font-size:11px;cursor:pointer" on:click=move |_| {
                                    let text = goal.get().map(|el| el.value()).unwrap_or_default();
                                    if text.trim().is_empty() { return; }
                                    leptos::task::spawn_local(async move {
                                        match session::post_action("/api/herdr/orchestrate", serde_json::json!({"goal": text, "sender": "Operator"})).await {
                                            Ok(value) => {
                                                let seq = value.pointer("/message/seq").and_then(Value::as_u64);
                                                session::set_notice(format!("Scuttle orchestrated mission (seq #{})", seq.map(|n| n.to_string()).unwrap_or_else(|| "?".into())));
                                            }
                                            Err(err) => session::set_notice(format!("Action error: {}", err.message)),
                                        }
                                    });
                                }>"Orchestrate"</button>
                            </div>
                        </div>
                        <div style="background:#071424;border:1px solid #1a3c5a;border-radius:8px;padding:10px">
                            <div style="font-size:11px;font-weight:800;color:#00ff9d;margin-bottom:6px">"📨 Post Cooperative Slice Message"</div>
                            <div style="display:flex;gap:4px;flex-wrap:wrap">
                                <select node_ref=msg_to style="background:#040a14;border:1px solid #255a74;border-radius:5px;padding:5px;color:#fff;font-size:11px">
                                    {options.iter().map(|a| view! { <option value=a.id.to_string()>{format!("{} ({})", a.name, a.id)}</option> }).collect_view()}
                                    <option value="scuttle">"Scuttle (scuttle)"</option>
                                </select>
                                <select node_ref=msg_tool style="background:#040a14;border:1px solid #255a74;border-radius:5px;padding:5px;color:#fff;font-size:11px">
                                    <option value="">"normal"</option>
                                    <option value="shell">"shell"</option>
                                    <option value="spawn_thread">"spawn_thread"</option>
                                    <option value="sleep">"sleep"</option>
                                    <option value="gemini_heavy">"gemini_heavy"</option>
                                    <option value="orchestrate">"orchestrate"</option>
                                    <option value="oversee">"oversee"</option>
                                </select>
                                <input node_ref=msg type="text" placeholder="Slice prompt…" style="flex:1;min-width:130px;background:#040a14;border:1px solid #255a74;border-radius:5px;padding:5px 8px;color:#fff;font-size:11px" />
                                <button type="button" style="background:#00ff9d;border:0;border-radius:5px;padding:5px 10px;color:#021018;font-weight:800;font-size:11px;cursor:pointer" on:click=move |_| {
                                    let to = msg_to.get().map(|el| el.value()).unwrap_or_else(|| "triton".into());
                                    let tool = msg_tool.get().map(|el| el.value()).unwrap_or_default();
                                    let content = msg.get().map(|el| el.value()).unwrap_or_default();
                                    if content.trim().is_empty() && tool.is_empty() { return; }
                                    leptos::task::spawn_local(async move {
                                        match session::post_action("/api/herdr/message", serde_json::json!({"from":"Operator","to":to,"topic":"herdr:board","content":content,"tool":tool})).await {
                                            Ok(value) => {
                                                let seq = value.pointer("/message/seq").and_then(Value::as_u64);
                                                session::set_notice(format!("Posted slice #{}", seq.map(|n| n.to_string()).unwrap_or_else(|| "?".into())));
                                            }
                                            Err(err) => session::set_notice(format!("Action error: {}", err.message)),
                                        }
                                    });
                                }>"Post"</button>
                            </div>
                        </div>
                    </div>
                    <div style="background:#071424;border:1px solid #1a3c5a;border-radius:8px;padding:10px;margin-bottom:10px">
                        <div style="font-size:11px;font-weight:800;color:#feca57;margin-bottom:6px">"🧵 Spawn Parallel Subagents"</div>
                        <div style="display:flex;gap:6px;flex-wrap:wrap">
                            <select node_ref=parent style="background:#040a14;border:1px solid #255a74;border-radius:5px;padding:5px;color:#fff;font-size:11px">
                                <option value="triton">"triton"</option>
                                <option value="ursula">"ursula"</option>
                                <option value="sebastian">"sebastian"</option>
                                <option value="scuttle">"scuttle"</option>
                            </select>
                            <input node_ref=role type="text" placeholder="Worker role (e.g. Mesh Auditor)" style="width:180px;background:#040a14;border:1px solid #255a74;border-radius:5px;padding:5px 8px;color:#fff;font-size:11px" />
                            <input node_ref=directive type="text" placeholder="Task directive…" style="flex:1;min-width:180px;background:#040a14;border:1px solid #255a74;border-radius:5px;padding:5px 8px;color:#fff;font-size:11px" />
                            <input node_ref=count type="number" min="1" max="8" value="1" style="width:54px;background:#040a14;border:1px solid #255a74;border-radius:5px;padding:5px;color:#fff;font-size:11px" />
                            <button type="button" style="background:#feca57;border:0;border-radius:5px;padding:5px 12px;color:#021018;font-weight:800;font-size:11px;cursor:pointer" on:click=move |_| {
                                let parent_id = parent.get().map(|el| el.value()).unwrap_or_else(|| "triton".into());
                                let role = role.get().map(|el| el.value()).filter(|s| !s.trim().is_empty()).unwrap_or_else(|| "Parallel Subagent Worker".into());
                                let directive = directive.get().map(|el| el.value()).filter(|s| !s.trim().is_empty()).unwrap_or_else(|| "Verify zero-GC slice execution".into());
                                let count = count.get().and_then(|el| el.value().parse::<u32>().ok()).unwrap_or(1).clamp(1, 8);
                                leptos::task::spawn_local(async move {
                                    match session::post_action("/api/herdr/spawn", serde_json::json!({"parent_id": parent_id, "role": role, "directive": directive, "count": count})).await {
                                        Ok(value) => {
                                            let n = value.get("spawned_count").and_then(Value::as_u64).unwrap_or(0);
                                            session::set_notice(format!("Spawned {n} worker(s) under {parent_id}"));
                                        }
                                        Err(err) => {
                                            if err.status == 403 || err.data.get("tyler_blocked").and_then(Value::as_bool).unwrap_or(false) {
                                                session::set_notice(format!("Tyler Gate blocked spawn: {}", err.message));
                                            } else {
                                                session::set_notice(format!("Action error: {}", err.message));
                                            }
                                        }
                                    }
                                });
                            }>"Spawn"</button>
                        </div>
                    </div>
                    <div style="display:grid;grid-template-columns:repeat(auto-fit,minmax(320px,1fr));gap:10px">
                        <div style="background:#040b16;border:1px solid #162c46;border-radius:8px;max-height:240px;overflow:auto">
                            <div style="padding:7px 9px;font-size:11px;font-weight:800;color:#6ce9ff;border-bottom:1px solid #12263c">"In-Order Message Board"</div>
                            {if board.is_empty() {
                                view! { <div style="padding:10px;color:#8ba4be;font-size:11px">"No board messages yet."</div> }.into_any()
                            } else {
                                board.into_iter().take(14).map(|m| {
                                    let seq = m.get("seq").map(|v| v.to_string()).unwrap_or_default();
                                    let from = json_str(&m, "from");
                                    let to = json_str(&m, "to");
                                    let kind = json_str(&m, "kind");
                                    let topic = json_str(&m, "topic");
                                    let content = json_str(&m, "content");
                                    view! {
                                        <div style="padding:6px 8px;border-bottom:1px solid #12263c;font-size:11px">
                                            <div style="display:flex;justify-content:space-between;color:#6ce9ff;font-size:10px">
                                                <span><b>{format!("#{seq}")}</b>{format!(" · {from} → {to} [{kind}]")}</span>
                                                <span style="color:#8ba4be">{topic}</span>
                                            </div>
                                            <div style="color:#e2f3ff;margin-top:2px;white-space:pre-wrap">{content}</div>
                                        </div>
                                    }
                                }).collect_view().into_any()
                            }}
                        </div>
                        <div style="background:#040b16;border:1px solid #162c46;border-radius:8px;max-height:240px;overflow:auto">
                            <div style="padding:7px 9px;font-size:11px;font-weight:800;color:#00ff9d;border-bottom:1px solid #12263c">{format!("Executor Thread Pool ({})", threads.len())}</div>
                            <table style="width:100%;border-collapse:collapse"><tbody>
                                {threads.into_iter().map(|t| {
                                    let name = format!("{} {}", json_str(&t, "avatar"), json_str(&t, "name"));
                                    let state = json_str(&t, "state");
                                    let color = if state == "running_slice" { "#00ff9d" } else { "#6ce9ff" };
                                    let slices = t.get("slices_executed").and_then(Value::as_u64).unwrap_or(0);
                                    let output = json_str(&t, "last_output");
                                    view! {
                                        <tr style="border-bottom:1px solid #12263c;font-size:11px">
                                            <td style="padding:5px 6px;color:#fff;font-weight:700">{name}</td>
                                            <td style=format!("padding:5px 6px;color:{color}")>{state}</td>
                                            <td style="padding:5px 6px;color:#feca57">{slices}</td>
                                            <td style="padding:5px 6px;color:#a0b8d0;max-width:340px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis">{output}</td>
                                        </tr>
                                    }
                                }).collect_view()}
                            </tbody></table>
                        </div>
                    </div>
                </div>
            }
        }}
    }
}

fn tyler(action: &'static str, lockdown_toggle: bool) {
    leptos::task::spawn_local(async move {
        let body = if lockdown_toggle {
            serde_json::json!({ "action": "set_lockdown", "lockdown": action == "lock" })
        } else {
            serde_json::json!({ "action": action })
        };
        match session::post_action("/api/herdr/tyler", body).await {
            Ok(value) => {
                if action == "health_sweep" {
                    let online = value.pointer("/result/services_online").and_then(Value::as_u64);
                    let total = value.pointer("/result/services_total").and_then(Value::as_u64);
                    let threads = value.pointer("/result/pool_threads").and_then(Value::as_u64);
                    session::set_notice(format!(
                        "Tyler health sweep: {}/{} services online ({} threads)",
                        online.unwrap_or(0),
                        total.unwrap_or(0),
                        threads.map(|n| n.to_string()).unwrap_or_else(|| "?".into())
                    ));
                } else {
                    session::set_notice(format!("Tyler action '{action}' completed"));
                }
            }
            Err(err) => session::set_notice(format!("Action error: {}", err.message)),
        }
    });
}

fn json_str(value: &Value, key: &str) -> String {
    value.get(key).and_then(Value::as_str).unwrap_or("").to_string()
}

#[component]
fn BlackboardTab(hooks: UiHooks, agents: Memo<Vec<AgentView>>) -> impl IntoView {
    let title = NodeRef::<Input>::new();
    let track = NodeRef::<Input>::new();
    let owner = NodeRef::<Select>::new();
    let prio = NodeRef::<Select>::new();
    let details = NodeRef::<Input>::new();
    view! {
        <div style="background:#071424;border:1px solid #267386;border-radius:8px;padding:10px;margin-bottom:10px">
            <div style="font-size:11px;font-weight:800;color:#6ce9ff;margin-bottom:6px">"Add Swarm Blackboard Card"</div>
            <div style="display:flex;gap:6px;flex-wrap:wrap;margin-bottom:6px">
                <input node_ref=title type="text" placeholder="Task title…" style="flex:2;min-width:180px;background:#040a14;border:1px solid #255a74;border-radius:5px;padding:6px 8px;color:#fff;font-size:11px" />
                <input node_ref=track type="text" value="Strategic Product Suggestions" style="width:190px;background:#040a14;border:1px solid #255a74;border-radius:5px;padding:6px 8px;color:#fff;font-size:11px" />
                <select node_ref=owner style="background:#040a14;border:1px solid #255a74;border-radius:5px;padding:6px;color:#fff;font-size:11px">
                    {move || agents.get().into_iter().map(|a| view! { <option value=a.id.to_string()>{a.name}</option> }).collect_view()}
                </select>
                <select node_ref=prio style="background:#040a14;border:1px solid #255a74;border-radius:5px;padding:6px;color:#fff;font-size:11px">
                    <option value="CRITICAL">"CRITICAL"</option>
                    <option value="HIGH" selected>"HIGH"</option>
                    <option value="MEDIUM">"MEDIUM"</option>
                </select>
            </div>
            <div style="display:flex;gap:6px">
                <input node_ref=details type="text" placeholder="Details / verification criteria…" style="flex:1;background:#040a14;border:1px solid #255a74;border-radius:5px;padding:6px 8px;color:#fff;font-size:11px" />
                <button type="button" style="background:#00ff9d;border:0;border-radius:5px;padding:6px 12px;color:#021018;font-weight:800;font-size:11px;cursor:pointer" on:click=move |_| {
                    let title_text = title.get().map(|el| el.value()).unwrap_or_default();
                    if title_text.trim().is_empty() { return; }
                    let track_text = track.get().map(|el| el.value()).unwrap_or_else(|| "Strategic Product Suggestions".into());
                    let owner_id = owner.get().map(|el| el.value()).unwrap_or_else(|| "triton".into());
                    let priority = prio.get().map(|el| el.value()).unwrap_or_else(|| "HIGH".into());
                    let detail_text = details.get().map(|el| el.value()).unwrap_or_default();
                    if let Some(el) = title.get() { el.set_value(""); }
                    if let Some(el) = details.get() { el.set_value(""); }
                    leptos::task::spawn_local(async move {
                        match session::post_action("/api/blackboard", serde_json::json!({"action":"add","title":title_text,"track":track_text,"owner":owner_id,"priority":priority,"details":detail_text})).await {
                            Ok(_) => session::set_notice("Blackboard updated (add)"),
                            Err(err) => session::set_notice(format!("Action error: {}", err.message)),
                        }
                    });
                }>"+ Add Card"</button>
            </div>
        </div>
        <div style="display:flex;flex-direction:column;gap:8px;max-height:360px;overflow:auto">
            {move || {
                let cards = hooks.data.get().blackboard.as_array().cloned().unwrap_or_default();
                if cards.is_empty() {
                    view! { <div style="color:#8ba4be;font-size:12px;padding:12px">"No blackboard cards loaded."</div> }.into_any()
                } else {
                    cards.into_iter().map(|card| {
                        let id = json_str(&card, "id");
                        let status = json_str(&card, "status");
                        let color = match status.as_str() { "done" => "#00ff9d", "in_progress" => "#feca57", _ => "#6ce9ff" };
                        let toggle_id = id.clone();
                        let delete_id = id.clone();
                        view! {
                            <div style="background:#071424;border:1px solid #1a3c5a;border-radius:8px;padding:10px;display:flex;flex-direction:column;gap:5px">
                                <div style="display:flex;justify-content:space-between;gap:8px;align-items:center">
                                    <span style="font-weight:800;font-size:12px;color:#fff">{json_str(&card, "title")}</span>
                                    <div style="display:flex;gap:6px;align-items:center;font-size:10px">
                                        <span style="padding:2px 6px;border-radius:4px;background:#0d2238;color:#feca57">{json_str(&card, "priority")}</span>
                                        <span style=format!("padding:2px 6px;border-radius:4px;background:#0d2238;color:{color};text-transform:uppercase")>{if status.is_empty() { "todo".to_string() } else { status }}</span>
                                    </div>
                                </div>
                                <div style="font-size:10.5px;color:#6ce9ff">{format!("{} · Owner: {} · ID: {}", json_str(&card, "track"), if json_str(&card, "owner").is_empty() { "triton".into() } else { json_str(&card, "owner") }, id)}</div>
                                <div style="display:flex;gap:6px;margin-top:4px">
                                    <button type="button" style="background:#0d2238;border:1px solid #267386;border-radius:5px;padding:4px 9px;color:#6ce9ff;font-size:10.5px;cursor:pointer" on:click=move |_| board_action("toggle", toggle_id.clone())>"Cycle Status"</button>
                                    <button type="button" style="background:#2b1116;border:1px solid #7f1d1d;border-radius:5px;padding:4px 9px;color:#fca5a5;font-size:10.5px;cursor:pointer" on:click=move |_| board_action("delete", delete_id.clone())>"Delete"</button>
                                </div>
                            </div>
                        }
                    }).collect_view().into_any()
                }
            }}
        </div>
    }
}

fn board_action(action: &'static str, id: String) {
    leptos::task::spawn_local(async move {
        match session::post_action("/api/blackboard", serde_json::json!({"action": action, "id": id})).await {
            Ok(_) => session::set_notice(format!("Blackboard updated ({action})")),
            Err(err) => session::set_notice(format!("Action error: {}", err.message)),
        }
    });
}

#[component]
fn ClusterTab(hooks: UiHooks) -> impl IntoView {
    view! {
        {move || {
            let data = hooks.data.get();
            let services = data.cluster.get("services").and_then(Value::as_object).cloned();
            let radio = data.radio.clone();
            let active = radio.get("active_daughter").cloned().unwrap_or(Value::Null);
            let daughters = radio.get("daughters").and_then(Value::as_array).cloned().unwrap_or_default();
            let logs = data.logs.as_array().cloned().unwrap_or_default();
            view! {
                <div>
                    <div style="margin-bottom:10px">
                        <div style="font-size:12px;font-weight:800;color:#6ce9ff;margin-bottom:6px">"📡 Live Cluster Health (:8899/api/cluster/health)"</div>
                        <div style="display:grid;grid-template-columns:repeat(auto-fit,minmax(200px,1fr));gap:8px">
                            {match services {
                                Some(map) if !map.is_empty() => map.into_iter().map(|(name, info)| {
                                    let online = info.get("online").and_then(Value::as_bool).unwrap_or(false);
                                    let endpoint = json_str(&info, "endpoint");
                                    let color = if online { "#00ff9d" } else { "#f87171" };
                                    view! {
                                        <div style=format!("background:#091424;padding:8px;border-radius:6px;border-left:3px solid {color}")>
                                            <div style="display:flex;justify-content:space-between;font-weight:700;color:#fff;font-size:11.5px">
                                                <span>{name}</span>
                                                <span style=format!("color:{color}")>{if online { "ONLINE" } else { "OFFLINE" }}</span>
                                            </div>
                                            <div style="color:#8ba4be;font-size:10.5px"><code>{endpoint}</code></div>
                                        </div>
                                    }
                                }).collect_view().into_any(),
                                _ => view! { <div style="color:#8ba4be;font-size:11px">"Cluster health unavailable — check endpoint connection."</div> }.into_any(),
                            }}
                        </div>
                    </div>
                    <div style="background:#071424;border:1px solid #1a3c5a;border-radius:8px;padding:10px;margin-bottom:10px">
                        <div style="font-size:12px;font-weight:800;color:#feca57;margin-bottom:4px">"📻 Seven Daughters 24/7 Siren Theater"</div>
                        <div style="font-size:11px;color:#e2f3ff;margin-bottom:6px">
                            {if active.is_object() {
                                format!("{} ({}) · {} Hz · {} · Shift {}", json_str(&active, "name"), json_str(&active, "callsign"), json_str(&active, "freq"), json_str(&active, "genre"), json_str(&active, "shift"))
                            } else {
                                "Radio status unavailable".into()
                            }}
                        </div>
                        <div style="display:flex;gap:5px;flex-wrap:wrap">
                            {daughters.into_iter().enumerate().map(|(idx, daughter)| {
                                let name = json_str(&daughter, "name");
                                let hz = json_str(&daughter, "frequency_hz");
                                let on = json_str(&active, "name") == name;
                                let bg = if on { "#164e63" } else { "#0b192a" };
                                let border = if on { "#00f2fe" } else { "#1a3c5a" };
                                view! {
                                    <button type="button" style=format!("background:{bg};border:1px solid {border};border-radius:6px;padding:4px 8px;color:#e2f3ff;font-size:10.5px;cursor:pointer") on:click=move |_| {
                                        leptos::task::spawn_local(async move {
                                            let _ = session::post_action("/api/radio/control", serde_json::json!({"action":"set_daughter","index": idx})).await;
                                            session::refresh_all().await;
                                        });
                                    }>{format!("{name} · {hz}Hz")}</button>
                                }
                            }).collect_view()}
                        </div>
                    </div>
                    <div style="background:#040b16;border:1px solid #162c46;border-radius:8px;max-height:200px;overflow:auto">
                        <div style="padding:6px 8px;font-size:11px;font-weight:800;color:#00ff9d;border-bottom:1px solid #12263c">"Audit Log Tail (Last 25)"</div>
                        {if logs.is_empty() {
                            view! { <div style="padding:8px;color:#8ba4be;font-size:11px">"No recent office logs."</div> }.into_any()
                        } else {
                            let start = logs.len().saturating_sub(25);
                            logs.into_iter().skip(start).rev().map(|entry| {
                                let action = json_str(&entry, "action");
                                let target = json_str(&entry, "target_id");
                                let detail = if json_str(&entry, "directive").is_empty() { json_str(&entry, "reply") } else { json_str(&entry, "directive") };
                                view! {
                                    <div style="padding:4px 6px;border-bottom:1px solid #12263c;font-size:10.5px;color:#c7ecff"><b style="color:#6ce9ff">{format!("[{}]", if action.is_empty() { "LOG".into() } else { action })}</b>{format!(" {target}: {detail}")}</div>
                                }
                            }).collect_view().into_any()
                        }}
                    </div>
                </div>
            }
        }}
    }
}

#[component]
fn EndpointsTab(hooks: UiHooks) -> impl IntoView {
    let url = NodeRef::<Input>::new();
    view! {
        <div style="background:#071424;border:1px solid #267386;border-radius:8px;padding:12px">
            <div style="font-size:12px;font-weight:800;color:#6ce9ff;margin-bottom:6px">"Herdr Rust Office Endpoint Configuration"</div>
            <div style="display:flex;gap:6px;flex-wrap:wrap;margin-bottom:8px">
                <input node_ref=url type="url" prop:value=move || hooks.base.get() placeholder="http://127.0.0.1:8899 or https://office.example.com" style="flex:1;min-width:240px;background:#040a14;border:1px solid #255a74;border-radius:6px;padding:7px 10px;color:#fff;font-size:12px" />
                <button type="button" style="background:#00ff9d;border:0;border-radius:6px;padding:7px 12px;color:#021018;font-weight:800;font-size:11.5px;cursor:pointer" on:click=move |_| {
                    let raw = url.get().map(|el| el.value()).unwrap_or_default();
                    session::store_base(&raw);
                    session::disconnect_stream();
                    leptos::task::spawn_local(async {
                        session::refresh_all().await;
                        session::connect_stream();
                    });
                }>"Connect & Save"</button>
                <button type="button" style="background:#0d2238;border:1px solid #1a3c5a;border-radius:6px;padding:7px 12px;color:#9bdfff;font-size:11.5px;cursor:pointer" on:click=move |_| {
                    session::store_base("http://127.0.0.1:8899");
                    leptos::task::spawn_local(async {
                        session::refresh_all().await;
                        session::connect_stream();
                    });
                }>"Reset Default"</button>
            </div>
            <div style="font-size:11px;color:#a0b8d0;margin-bottom:8px">
                "Status: "
                <b style=move || format!("color:{}", if hooks.data.get().online { "#00ff9d" } else { "#fbbf24" })>
                    {move || {
                        let data = hooks.data.get();
                        if data.online { "Connected".into() } else if data.error.is_empty() { "Disconnected".into() } else { data.error }
                    }}
                </b>
            </div>
            <div style="display:flex;gap:8px;flex-wrap:wrap;font-size:11px">
                {move || {
                    let base = hooks.base.get();
                    if base.is_empty() { return None; }
                    Some(view! {
                        <span>
                            <a href=format!("{base}/") target="_blank" rel="noopener noreferrer" style="color:#6ce9ff;text-decoration:none;padding:5px 10px;background:#0d2238;border:1px solid #1a3c5a;border-radius:6px">"Open Full 3D Office ↗"</a>
                            " "
                            <a href=format!("{base}/wiki") target="_blank" rel="noopener noreferrer" style="color:#00ff9d;text-decoration:none;padding:5px 10px;background:#0d2238;border:1px solid #00ff9d;border-radius:6px">"Open Live Wiki ↗"</a>
                        </span>
                    })
                }}
                <a href="http://127.0.0.1:5050/" target="_blank" rel="noopener noreferrer" style="color:#feca57;text-decoration:none;padding:5px 10px;background:#0d2238;border:1px solid #feca57;border-radius:6px">"Open Codex Studio (:5050) ↗"</a>
            </div>
            {move || if hooks.embed.get() && !hooks.base.get().is_empty() {
                let base = hooks.base.get();
                view! {
                    <div style="margin-top:10px">
                        <div style="display:flex;justify-content:space-between;align-items:center;margin-bottom:6px">
                            <span style="font-size:11px;color:#00ff9d">{format!("Embedded Herdr 3D Office Frame ({base})")}</span>
                            <button type="button" style="background:#2b1116;border:1px solid #7f1d1d;border-radius:5px;padding:4px 9px;color:#fca5a5;font-size:11px;cursor:pointer" on:click=move |_| hooks.embed.set(false)>"Unload Frame"</button>
                        </div>
                        <iframe src=format!("{base}/") title="Kuroshio 3D Office" style="width:100%;height:520px;border:1px solid #267386;border-radius:8px;background:#02060d"></iframe>
                    </div>
                }.into_any()
            } else {
                view! {
                    <div style="margin-top:10px">
                        <button type="button" disabled=move || hooks.base.get().is_empty() style="background:#0d2238;border:1px solid #43d4e5;border-radius:6px;padding:7px 12px;color:#6ce9ff;font-weight:700;font-size:11.5px;cursor:pointer" on:click=move |_| hooks.embed.set(true)>"Load Embedded 3D Office Frame"</button>
                    </div>
                }.into_any()
            }}
        </div>
    }
}
