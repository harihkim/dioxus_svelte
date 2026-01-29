use dioxus::prelude::*;

#[test]
fn sit_macro_compiles() {
    let _ = sit! {
        <div class="hello">
            "Hello World"
        </div>
    };
}

#[test]
fn sit_with_attributes() {
    let hidden = true;
    let _ = sit! {
        <div hidden id="my-id">
            <h1 class="title">"Title"</h1>
        </div>
    };
}

#[test]
fn sit_mixed_rsx() {
    // Since we implemented it in BodyNode, rsx! should also support it
    let _ = rsx! {
        <div />
    };

    // And sit! should support rsx syntax too (standard struct syntax)
    let _ = sit! {
        div { "hello" }
    };
}
