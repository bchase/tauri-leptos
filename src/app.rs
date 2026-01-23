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

#[component]
pub fn App() -> impl IntoView {
    // leptos_dom::log!("hi");
    //     spawn_local(async move {
    //         let new_msg = invoke("list_people", []).await.as_string().unwrap();
    //     });

    // let (count, set_count) = signal(0);

    // let (name, set_name) = signal(String::new());
    // let (greet_msg, set_greet_msg) = signal(String::new());

    // let update_name = move |ev| {
    //     let v = event_target_value(&ev);
    //     set_name.set(v);
    // };

    // let greet = move |ev: SubmitEvent| {
    //     ev.prevent_default();
    //     spawn_local(async move {
    //         let name = name.get_untracked();
    //         if name.is_empty() {
    //             return;
    //         }

    //         // let rows: Vec<Person> = commands::list_people().await.unwrap();
    //         // // rows.iter().for_each(|p| leptos_dom::log!("{}", p.name));
    //         // set_people.set(rows);

    //         let new_msg = commands::greet(&name).await.unwrap();
    //         set_greet_msg.set(new_msg);
    //     });
    // };

    let (people, set_people) = signal(vec![]);

    spawn_local(async move {
        let rows: Vec<Person> = commands::list_people().await.unwrap();
        // rows.iter().for_each(|p| leptos_dom::log!("{}", p.name));
        set_people.set(rows);
    });

    let (name, set_name) = signal(String::new());

    let update_name = move |ev| {
        let str = event_target_value(&ev);
        set_name.set(str);
    };

    let insert_person = move |ev: SubmitEvent| {
        ev.prevent_default();
        let name = name.get().to_string();
        spawn_local(async move {
            let person: Person = commands::insert_person(name).await.unwrap();
            set_people.update(|people| people.push(person));
        })
    };

    let delete_person = Action::new_local(move |id: &i64| {
        let id = *id;
        async move {
            let person = commands::delete_person(id).await.unwrap();
            set_people.update(|people| people.retain(|person| person.id != id));
        }
    });

    view! {
        <main class="container">
            <form on:submit=insert_person>
                <input on:input=update_name />
                <button type="submit">Add</button>
            </form>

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
                        key=|row| row.id
                        children=move |row| {
                            view! {
                                <tr>
                                    <td>{ row.id }</td>
                                    <td>{ row.name }</td>
                                    <td>
                                        <button
                                            on:click=move |_| {
                                                delete_person.dispatch_local(row.id);
                                            }
                                        >
                                            Delete
                                        </button>
                                    </td>
                                </tr>
                            }
                        }
                    />
                </tbody>
            </table>

            // <h1>"Welcome to Tauri + Leptos"</h1>

            // <div class="row">
            //     <a href="https://tauri.app" target="_blank">
            //         <img src="public/tauri.svg" class="logo tauri" alt="Tauri logo"/>
            //     </a>
            //     <a href="https://docs.rs/leptos/" target="_blank">
            //         <img src="public/leptos.svg" class="logo leptos" alt="Leptos logo"/>
            //     </a>
            // </div>
            // <p>"Click on the Tauri and Leptos logos to learn more."</p>

            // <form class="row" on:submit=greet>
            //     <input
            //         id="greet-input"
            //         placeholder="Enter a name..."
            //         on:input=update_name
            // // let args = serde_wasm_bindgen::to_value(&GreetArgs { name: &name }).unwrap();
            // // let new_msg = invoke("greet", args).await.as_string().unwrap();
            //     />
            //     <button type="submit">"Greet"</button>
            // </form>
            // <p>{ move || greet_msg.get() }</p>

            // <button
            //   on:click=move |_| {
            //     set_count.update(|n| { *n += 1 });
            //   }
            // >+</button>
            // <p>{ move || count.get().to_string() }</p>
        </main>
    }
}
