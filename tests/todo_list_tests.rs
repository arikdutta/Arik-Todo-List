use leptos::prelude::*;
use wasm_bindgen_test::*;

// TODO: Implement this helper function to create todo list signals and operations
// This function should return: (todos_signal, new_todo_signal, add_todo_fn, remove_todo_fn)
// Hint: Create RwSignals for todos and new_todo, then implement add and remove functions
fn create_test_todo_list() -> (
    RwSignal<Vec<String>>,
    RwSignal<String>,
    Box<dyn Fn()>,
    Box<dyn Fn(usize)>,
) {
    let todos = RwSignal::new(vec![]); // Wrong - should start with "Learn Leptos"
    let new_todo = RwSignal::new(String::new());

    let add_todo = Box::new(|| {}); // Empty - needs implementation
    let remove_todo = Box::new(|_index: usize| {}); // Empty - needs implementation

    (todos, new_todo, add_todo, remove_todo)
}

#[wasm_bindgen_test]
fn test_todo_list_initial_state() {
    let (todos, new_todo, _, _) = create_test_todo_list();

    assert_eq!(todos.get().len(), 1);
    assert_eq!(todos.get()[0], "Learn Leptos");
    assert_eq!(new_todo.get(), "");
}

#[wasm_bindgen_test]
fn test_add_single_todo() {
    let (todos, new_todo, add_todo, _) = create_test_todo_list();

    new_todo.set("Build an app".to_string());
    add_todo();

    assert_eq!(todos.get().len(), 2);
    assert_eq!(todos.get()[1], "Build an app");
    assert_eq!(new_todo.get(), "");
}

#[wasm_bindgen_test]
fn test_add_multiple_todos() {
    let (todos, new_todo, add_todo, _) = create_test_todo_list();

    let todos_to_add = vec!["Task 1", "Task 2", "Task 3"];

    for task in todos_to_add {
        new_todo.set(task.to_string());
        add_todo();
    }

    assert_eq!(todos.get().len(), 4);
    assert_eq!(todos.get()[1], "Task 1");
    assert_eq!(todos.get()[2], "Task 2");
    assert_eq!(todos.get()[3], "Task 3");
}

#[wasm_bindgen_test]
fn test_remove_todo() {
    let (todos, _, _, remove_todo) = create_test_todo_list();

    // Manually add todos for testing
    todos.update(|t| {
        t.push("Build an app".to_string());
        t.push("Deploy to production".to_string());
    });

    remove_todo(1);

    assert_eq!(todos.get().len(), 2);
    assert_eq!(todos.get()[0], "Learn Leptos");
    assert_eq!(todos.get()[1], "Deploy to production");
}

#[wasm_bindgen_test]
fn test_remove_first_todo() {
    let (todos, _, _, remove_todo) = create_test_todo_list();

    todos.update(|t| {
        t.push("Second".to_string());
        t.push("Third".to_string());
    });

    remove_todo(0);

    assert_eq!(todos.get().len(), 2);
    assert_eq!(todos.get()[0], "Second");
    assert_eq!(todos.get()[1], "Third");
}

#[wasm_bindgen_test]
fn test_remove_last_todo() {
    let (todos, _, _, remove_todo) = create_test_todo_list();

    todos.update(|t| {
        t.push("Second".to_string());
        t.push("Third".to_string());
    });

    remove_todo(2);

    assert_eq!(todos.get().len(), 2);
    assert_eq!(todos.get()[0], "Learn Leptos");
    assert_eq!(todos.get()[1], "Second");
}

#[wasm_bindgen_test]
fn test_empty_todo_not_added() {
    let (todos, new_todo, add_todo, _) = create_test_todo_list();

    new_todo.set("".to_string());
    add_todo();

    assert_eq!(todos.get().len(), 1);
}

#[wasm_bindgen_test]
fn test_whitespace_only_todo_not_added() {
    let (todos, new_todo, add_todo, _) = create_test_todo_list();

    new_todo.set("   ".to_string());
    add_todo();

    assert_eq!(todos.get().len(), 1);
}

#[wasm_bindgen_test]
fn test_todo_with_leading_trailing_whitespace() {
    let (todos, new_todo, add_todo, _) = create_test_todo_list();

    new_todo.set("  Important task  ".to_string());
    add_todo();

    assert_eq!(todos.get().len(), 2);
    assert_eq!(todos.get()[1], "  Important task  ");
}

#[wasm_bindgen_test]
fn test_clear_new_todo_after_adding() {
    let (_, new_todo, add_todo, _) = create_test_todo_list();

    new_todo.set("New task".to_string());
    add_todo();

    assert_eq!(new_todo.get(), "");
}

#[wasm_bindgen_test]
fn test_update_new_todo_text() {
    let (_, new_todo, _, _) = create_test_todo_list();

    new_todo.set("First".to_string());
    assert_eq!(new_todo.get(), "First");

    new_todo.set("Second".to_string());
    assert_eq!(new_todo.get(), "Second");
}

#[wasm_bindgen_test]
fn test_remove_all_todos() {
    let (todos, _, _, remove_todo) = create_test_todo_list();

    todos.update(|t| {
        t.push("Task 2".to_string());
        t.push("Task 3".to_string());
    });

    while todos.get().len() > 0 {
        remove_todo(0);
    }

    assert_eq!(todos.get().len(), 0);
}

#[wasm_bindgen_test]
fn test_add_and_remove_mixed_operations() {
    let (todos, new_todo, add_todo, remove_todo) = create_test_todo_list();

    // Add two todos
    new_todo.set("Task 1".to_string());
    add_todo();

    new_todo.set("Task 2".to_string());
    add_todo();

    assert_eq!(todos.get().len(), 3);

    // Remove middle one
    remove_todo(1);
    assert_eq!(todos.get().len(), 2);
    assert_eq!(todos.get()[0], "Learn Leptos");
    assert_eq!(todos.get()[1], "Task 2");
}

#[wasm_bindgen_test]
fn test_todo_list_with_special_characters() {
    let (todos, new_todo, add_todo, _) = create_test_todo_list();

    new_todo.set("Buy 🥕 & 🥦".to_string());
    add_todo();

    assert_eq!(todos.get().len(), 2);
    assert_eq!(todos.get()[1], "Buy 🥕 & 🥦");
}

#[wasm_bindgen_test]
fn test_todo_list_long_text() {
    let (todos, new_todo, add_todo, _) = create_test_todo_list();

    let long_text = "This is a very long todo item that contains a lot of text to test how the todo list handles longer content".to_string();
    new_todo.set(long_text.clone());
    add_todo();

    assert_eq!(todos.get().len(), 2);
    assert_eq!(todos.get()[1], long_text);
}
