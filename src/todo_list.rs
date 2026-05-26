use leptos::prelude::*;
use web_sys::KeyboardEvent;

#[derive(Clone)]
struct Todo {
    id: usize,
    text: String,
    completed: bool,
}

#[derive(Clone, PartialEq)]
enum Filter {
    All,
    Active,
    Done,
}

#[component]
pub fn TodoList() -> impl IntoView {
    let todos = RwSignal::new(Vec::<Todo>::new());
    let new_todo = RwSignal::new(String::new());
    let filter = RwSignal::new(Filter::All);
    let next_id = RwSignal::new(0usize);

    let add_todo = move || {
        let text = new_todo.get().trim().to_string();
        if !text.is_empty() {
            let id = next_id.get();
            todos.update(|t| t.push(Todo { id, text, completed: false }));
            next_id.update(|n| *n += 1);
            new_todo.set(String::new());
        }
    };

    let toggle_todo = move |id: usize| {
        todos.update(|t| {
            if let Some(todo) = t.iter_mut().find(|todo| todo.id == id) {
                todo.completed = !todo.completed;
            }
        });
    };

    let remove_todo = move |id: usize| {
        todos.update(|t| t.retain(|todo| todo.id != id));
    };

    let clear_completed = move |_| {
        todos.update(|t| t.retain(|todo| !todo.completed));
    };

    let active_count = move || todos.get().iter().filter(|t| !t.completed).count();

    let has_completed = move || todos.get().iter().any(|t| t.completed);

    let filtered_todos = move || {
        let f = filter.get();
        todos
            .get()
            .into_iter()
            .filter(move |t| match f {
                Filter::All => true,
                Filter::Active => !t.completed,
                Filter::Done => t.completed,
            })
            .collect::<Vec<_>>()
    };

    view! {
        <div class="app">
            <div class="container">

                <div class="header">
                    <h1 class="title">"Ariks Daily To Do List"</h1>
                    <p class="subtitle">"Stay on top of things"</p>
                </div>

                <div class="input-row">
                    <input
                        class="todo-input"
                        type="text"
                        placeholder="What needs to be done?"
                        prop:value=new_todo
                        on:input=move |ev| new_todo.set(event_target_value(&ev))
                        on:keypress=move |ev: KeyboardEvent| {
                            if ev.key() == "Enter" { add_todo() }
                        }
                    />
                    <button class="add-btn" on:click=move |_| add_todo()>"+ Add"</button>
                </div>

                <div class="filters">
                    <button
                        class="filter-btn"
                        class:active=move || filter.get() == Filter::All
                        on:click=move |_| filter.set(Filter::All)
                    >"All"</button>
                    <button
                        class="filter-btn"
                        class:active=move || filter.get() == Filter::Active
                        on:click=move |_| filter.set(Filter::Active)
                    >"Active"</button>
                    <button
                        class="filter-btn"
                        class:active=move || filter.get() == Filter::Done
                        on:click=move |_| filter.set(Filter::Done)
                    >"Done"</button>
                </div>

                <ul class="todo-list">
                    {move || {
                        let items = filtered_todos();
                        if items.is_empty() {
                            view! {
                                <div class="empty-state">
                                    <div class="empty-icon">"✓"</div>
                                    <div>"Nothing here yet"</div>
                                </div>
                            }.into_any()
                        } else {
                            items
                                .into_iter()
                                .map(|todo| {
                                    let id = todo.id;
                                    let text = todo.text.clone();
                                    let completed = todo.completed;
                                    view! {
                                        <li
                                            class="todo-item"
                                            class:completed=move || completed
                                        >
                                            <button
                                                class="check-btn"
                                                class:checked=move || completed
                                                on:click=move |_| toggle_todo(id)
                                            >
                                                {if completed { "✓" } else { "" }}
                                            </button>
                                            <span
                                                class="todo-text"
                                                class:done-text=move || completed
                                                on:click=move |_| toggle_todo(id)
                                            >
                                                {text}
                                            </span>
                                            <button
                                                class="remove-btn"
                                                on:click=move |_| remove_todo(id)
                                            >"✕"</button>
                                        </li>
                                    }
                                })
                                .collect::<Vec<_>>()
                                .into_any()
                        }
                    }}
                </ul>

                <div class="footer">
                    <span class="count">
                        {move || {
                            let n = active_count();
                            format!("{} item{} left", n, if n == 1 { "" } else { "s" })
                        }}
                    </span>
                    {move || has_completed().then(|| view! {
                        <button class="clear-btn" on:click=clear_completed>
                            "Clear completed"
                        </button>
                    })}
                </div>

            </div>
        </div>
    }
}
