use leptos::prelude::*;

/// Documentation for [`LoginPage`]
#[component]
pub fn LoginPage() -> impl IntoView {
    let (toast, _) = signal(true);

    view! {
        <div class="flex min-h-svh flex-col items-center justify-center bg-gray-100 p-6 md:p-10">
            <Show when=move || { toast.get() }>
                <div class="toast toast-center">
                    <div class="alert alert-info">
                        <span>New mail arrived.</span>
                    </div>
                    <div class="alert alert-success">
                        <span>Message sent successfully.</span>
                    </div>
                </div>
            </Show>
        </div>
    }
}
