use dioxus_rsx::SitCallBody;
use quote::quote;

#[test]
fn sit_basic() {
    let input = quote! {
        <div class="hello">
            "Hello World"
        </div>
    };

    let _cb: SitCallBody = syn::parse2(input).unwrap();
}

#[test]
fn sit_nested() {
    let input = quote! {
        <div class="container">
            <h1>"Title"</h1>
            <p>"Content"</p>
        </div>
    };

    let _cb: SitCallBody = syn::parse2(input).unwrap();
}

#[test]
fn sit_attributes() {
    let input = quote! {
        <button class="btn" disabled onclick={move |_| println!("clicked")}>
            "Click me"
        </button>
    };

    let _cb: SitCallBody = syn::parse2(input).unwrap();
}

#[test]
fn sit_self_closing() {
    let input = quote! {
        <div />
        <br />
        <input type="text" />
    };

    let _cb: SitCallBody = syn::parse2(input).unwrap();
}

#[test]
fn sit_interpolated_attributes() {
    let input = quote! {
        <div class={format!("class-{}", 1)} />
    };

    let _cb: SitCallBody = syn::parse2(input).unwrap();
}

#[test]
fn sit_control_flow() {
    let input = quote! {
        <div class="list">
            if true {
                <p>"True"</p>
            }
            for i in 0..10 {
                <div>"{i}"</div>
            }
        </div>
    };

    let _cb: SitCallBody = syn::parse2(input).unwrap();
}
