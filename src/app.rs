use leptos::*;
use crate::components::{Searchbar, ReactionsMonitor, RecallsPanel, RiskVisualization, QuickLinks};

#[component]
pub fn App() -> impl IntoView {
    let (search_query, set_search_query) = create_signal(String::new());

    view! {
        <div class="min-h-screen bg-slate-50 flex flex-col font-sans">
            <header class="bg-secondary text-white shadow-md py-6 px-4 md:px-8">
                <div class="max-w-7xl mx-auto flex flex-col md:flex-row justify-between items-center gap-4">
                    <div class="flex items-center space-x-3">
                        <svg class="w-8 h-8 text-primary" fill="currentColor" viewBox="0 0 20 20">
                            <path fill-rule="evenodd" d="M10 2a8 8 0 100 16 8 8 0 000-16zm1 11H9v-2h2v2zm0-4H9V5h2v4z" clip-rule="evenodd" />
                        </svg>
                        <h1 class="text-2xl font-bold tracking-wide">"FDA Safety Guard"</h1>
                    </div>
                    <p class="text-slate-300 text-sm font-medium">"Monitoreo Científico en Tiempo Real"</p>
                </div>
            </header>

            <main class="flex-grow max-w-7xl mx-auto w-full p-4 md:p-8 grid grid-cols-1 lg:grid-cols-3 gap-8">
                <div class="lg:col-span-2 space-y-8">
                    <section class="bg-white rounded-xl shadow-sm border border-slate-200 p-6 transition-all hover:shadow-md">
                        <h2 class="text-xl font-semibold text-slate-800 mb-4">"Buscador de Fármacos"</h2>
                        <Searchbar query=search_query set_query=set_search_query />
                        <QuickLinks set_query=set_search_query />
                    </section>
                    
                    <section class="bg-white rounded-xl shadow-sm border border-slate-200 p-6 transition-all hover:shadow-md">
                        <h2 class="text-xl font-semibold text-slate-800 mb-4">"Monitor de Reacciones Adversas"</h2>
                        <ReactionsMonitor query=search_query />
                    </section>

                    <section class="bg-white rounded-xl shadow-sm border border-slate-200 p-6 transition-all hover:shadow-md">
                        <h2 class="text-xl font-semibold text-slate-800 mb-4">"Visualización de Riesgos"</h2>
                        <RiskVisualization query=search_query />
                    </section>
                </div>

                <div class="space-y-8">
                    <section class="bg-white rounded-xl shadow-sm border border-slate-200 p-6 h-full transition-all hover:shadow-md">
                        <h2 class="text-xl font-semibold text-slate-800 mb-4 flex items-center text-danger">
                            <svg class="w-5 h-5 mr-2" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                                <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 9v2m0 4h.01m-6.938 4h13.856c1.54 0 2.502-1.667 1.732-3L13.732 4c-.77-1.333-2.694-1.333-3.464 0L3.34 16c-.77 1.333.192 3 1.732 3z" />
                            </svg>
                            "Alertas y Retiros (Recalls)"
                        </h2>
                        <RecallsPanel query=search_query />
                    </section>
                </div>
            </main>
            
            <footer class="bg-slate-800 text-slate-400 py-6 text-center text-sm">
                <p>"Datos proporcionados por openFDA. Plataforma demostrativa, no utilizar como consejo médico oficial."</p>
            </footer>
        </div>
    }
}
