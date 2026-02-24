use leptos::prelude::*;

/// Documentation for [`LoginPage`]
#[component]
pub fn LoginPage() -> impl IntoView {
  let (toast, _) = signal(false);

  view! {
    <div class="flex flex-col justify-center items-center p-6 bg-gray-100 md:p-10 min-h-svh">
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
          <div class="overflow-hidden p-0 card">
            <div class="grid p-0 md:grid-cols-2">
              <form class="p-6 md:p-8">
                <div class="flex flex-col gap-7 w-full">
                  // Header
                  <div class="flex flex-col gap-2 items-center text-center">
                    <h1 class="text-2xl font-bold">Welcome Back</h1>
                    <p class="text-muted-foreground text-balance">Login to your Notitia account</p>
                  </div>

                  // Email Field
                  <div class="flex flex-col gap-3 w-full">
                    <label
                      for="email"
                      class="flex gap-2 text-sm font-medium leading-snug input w-fit"
                    >
                      <input type="email" placeholder="example@gmail.com" />
                    </label>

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
