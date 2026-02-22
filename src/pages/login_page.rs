use leptos::prelude::*;

/// Documentation for [`LoginPage`]
#[component]
pub fn LoginPage() -> impl IntoView {
    let (toast, _) = signal(false);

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
            <div class="w-full max-w-sm md:max-w-3xl">
                <div class="flex flex-col gap-6">
                    <div class="card overflow-hidden p-0">
                        <div class="grid p-0 md:grid-cols-2">
                            <form class="p-6 md:p-8">
                                <div class="flex w-full flex-col gap-7">
                                    <div class="flex flex-col items-center gap-2 text-center">
                                        <h1 class="text-2xl font-bold">Welcome Back</h1>
                                        <p class="text-muted-foreground text-balance">
                                            Login to your Notitia account
                                        </p>
                                    </div>
                                </div>
                            </form>
                        </div>
                    </div>
                </div>
            </div>
        </div>
    }
}
