use leptos::leptos_dom;
use leptos::task::spawn_local;
use leptos::{ev::SubmitEvent, prelude::*};
use common::types::{Person};
use common::commands;
use leptos::web_sys;
// use serde::{Deserialize, Serialize};
// use wasm_bindgen::prelude::*;

// #[wasm_bindgen]
// extern "C" {
//     #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "core"])]
//     async fn invoke(cmd: &str, args: JsValue) -> JsValue;
// }

// #[derive(Serialize, Deserialize)]
// struct GreetArgs<'a> {
//     name: &'a str,
// }

#[derive(Debug, PartialEq, Copy, Clone)]
enum DeleteState {
    DeleteConfirm,
    DeleteHide,
    DeleteShow,
}

fn to_delete_state(
    person_id: &i64,
    id: Option<i64>,
) -> DeleteState {
    match id {
        None => DeleteState::DeleteShow,
        Some(id) if &id == person_id => DeleteState::DeleteConfirm,
        Some(_) => DeleteState::DeleteHide,
    }
}

#[component]
pub fn PersonTableRow(
    person: Person,
    delete_prompting: RwSignal<Option<i64>>,
    delete: Action<i64, ()>,
) -> impl IntoView {
    let person = person.clone();
    view! {
        <tr>
            <td>{ person.id }</td>
            <td>{ person.name }</td>
            <td>
            {
                move || match to_delete_state(&person.id, delete_prompting.get()) {
                    DeleteState::DeleteConfirm => {
                        view! {
                            <button
                                type="button"
                                on:click=move |ev| {
                                    ev.prevent_default();
                                    delete_prompting.set(None);
                                }
                            >
                                Cancel
                            </button>
                            <button
                                type="button"
                                on:click=move |ev| {
                                    ev.prevent_default();
                                    delete.dispatch_local(person.id);
                                }
                            >
                                Delete
                            </button>
                        }
                    }.into_any(),
                    DeleteState::DeleteHide => {
                        view! {
                        }
                    }.into_any(),
                    DeleteState::DeleteShow => {
                        view! {
                            <button
                                type="button"
                                on:click=move |ev| {
                                    ev.prevent_default();
                                    delete_prompting.set(Some(person.id));
                                }
                            >
                                Delete
                            </button>
                        }
                    }.into_any(),
                }
            }
            </td>
        </tr>
    }
}

#[component]
pub fn App() -> impl IntoView {
    let people = RwSignal::new(vec![]);

    spawn_local(async move {
        leptos_dom::log!("starting");
        let rows = commands::list_people().await.unwrap();
        people.set(rows);
    });

    let (name, set_name) = signal(String::new());

    // let update_name = move |ev: leptos::ev::InputEvent| {
    //     // let str = event_target_value(&ev);
    //     // set_name.set(str);
    //     set_name.set(ev.target().value());
    // };

    let insert_person = move |ev: SubmitEvent| {
        ev.prevent_default();
        let name = name.get().to_string();
        spawn_local(async move {
            match commands::insert_person(name).await {
                Ok(person) =>
                    people.update(|people| people.push(person)),
                Err(err) =>
                    leptos_dom::log!("insert failed: {:?}", err),
            }
        })
    };

    let delete_prompting = RwSignal::new(None);

    let delete = Action::new_local(move |id: &i64| {
        let id = *id;
        async move {
            match commands::delete_person(id).await {
                Ok(person) => {
                    people.update(|people| people.retain(|person| person.id != id));
                    delete_prompting.set(None);
                },

                Err(err) =>
                    leptos_dom::log!("delete failed: {:?}", err),
            }
        }
    });

    view! {
        <main class="container">
            <form on:submit=insert_person>
                // <input on:input=update_name />
                // <input on:input:target=update_name prop:value=name />
                <input on:input:target=move |ev| {
                    set_name.set(ev.target().value());
                } prop:value=name />
                <button type="submit">Add</button>
            </form>

            // <span>
            // { move || format!("{:?}", delete_prompting.get()) }
            // </span>

            <table>
                <thead>
                    <tr>
                        <th>ID</th>
                        <th>Name</th>
                        <th></th>
                    </tr>
                </thead>
                <tbody>
                    <For
                        each=move || people.get()
                        key=|person| person.id
                        children=move |person| {
                            view! {
                                <PersonTableRow person delete delete_prompting />
                            }
                        }
                    />
                </tbody>
            </table>
        </main>
    }
}
