use leptos::*;
use crate::api::{fetch_adverse_reactions, fetch_recent_recalls, fetch_drug_suggestions};

#[component]
pub fn Searchbar(query: ReadSignal<String>, set_query: WriteSignal<String>) -> impl IntoView {
    let (input, set_input) = create_signal(String::new());
    let (show_error, set_show_error) = create_signal(false);

    create_effect(move |_| {
        set_input.set(query.get());
        set_show_error.set(false);
    });

    // Recurso para sugerencias
    let suggestions = create_resource(
        move || input.get(),
        |prefix| async move { fetch_drug_suggestions(&prefix).await }
    );

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let val = input.get();
        if val.is_empty() { return; }
        
        // Simular validación: si hay sugerencias pero ninguna coincide exactamente, podríamos marcar error
        // Pero lo más fiable es disparar la búsqueda y que el ReactionsMonitor maneje el error 404
        set_query.set(val);
    };

    view! {
        <div class="relative">
            <form on:submit=on_submit class="flex space-x-4">
                <div class="relative flex-grow">
                    <div class="absolute inset-y-0 left-0 pl-3 flex items-center pointer-events-none">
                        <svg class="w-5 h-5 text-slate-400" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M21 21l-6-6m2-5a7 7 0 11-14 0 7 7 0 0114 0z" />
                        </svg>
                    </div>
                    <input
                        type="text"
                        class="block w-full pl-10 pr-3 py-2.5 border border-slate-300 rounded-lg leading-5 bg-slate-50 placeholder-slate-400 focus:outline-none focus:bg-white focus:ring-2 focus:ring-primary focus:border-primary sm:text-sm transition-colors duration-200"
                        placeholder="Escribe el nombre del fármaco..."
                        on:input=move |ev| {
                            set_input.set(event_target_value(&ev));
                            set_show_error.set(false);
                        }
                        prop:value=input
                    />
                    
                    // Lista de sugerencias (Autocomplete)
                    <Suspense fallback=|| ()>
                        {move || {
                            let list = suggestions.get().unwrap_or_default();
                            if !list.is_empty() && input.get() != query.get() {
                                view! {
                                    <ul class="absolute z-50 w-full mt-1 bg-white border border-slate-200 rounded-lg shadow-lg overflow-hidden">
                                        {list.into_iter().map(|item| {
                                            let term = item.clone();
                                            view! {
                                                <li 
                                                    on:click=move |_| {
                                                        set_query.set(term.clone());
                                                        set_input.set(term.clone());
                                                    }
                                                    class="px-4 py-2 hover:bg-slate-50 cursor-pointer text-sm text-slate-700 capitalize border-b border-slate-50 last:border-0"
                                                >
                                                    {item.to_lowercase()}
                                                </li>
                                            }
                                        }).collect_view()}
                                    </ul>
                                }.into_view()
                            } else {
                                view! { <div></div> }.into_view()
                            }
                        }}
                    </Suspense>
                </div>
                <button
                    type="submit"
                    class="inline-flex items-center px-5 py-2.5 border border-transparent text-sm font-medium rounded-lg shadow-sm text-white bg-primary hover:bg-sky-600 focus:outline-none focus:ring-2 focus:ring-offset-2 focus:ring-primary transition-all duration-200 active:scale-95"
                >
                    "Consultar"
                </button>
            </form>
            
            {move || show_error.get().then(|| view! {
                <p class="mt-2 text-xs text-red-500 font-medium">"No se encontraron medicamentos con ese nombre."</p>
            })}

            <div class="mt-3 text-sm text-slate-500">
                <span class="font-medium">"Filtro activo:"</span> " "
                {move || {
                    let q = query.get();
                    if q.is_empty() { "Ninguno (Ingresa un fármaco)".to_string() } else { q }
                }}
            </div>
        </div>
    }
}

fn translate_reaction(term: &str) -> String {
    match term.to_lowercase().as_str() {
        "nausea" => "Náuseas",
        "pain" => "Dolor",
        "headache" => "Dolor de cabeza",
        "fatigue" => "Fatiga",
        "dizziness" => "Mareos",
        "diarrhoea" => "Diarrea",
        "vomiting" => "Vómitos",
        "arthralgia" => "Dolor articular",
        "dyspnoea" => "Dificultad respiratoria",
        "pruritus" => "Picazón",
        "rash" => "Erupción cutánea",
        "pyrexia" => "Fiebre",
        "malaise" => "Malestar general",
        "myalgia" => "Dolor muscular",
        "insomnia" => "Insomnio",
        "anxiety" => "Ansiedad",
        "cough" => "Tos",
        "urticaria" => "Urticaria",
        "somnolence" => "Somnolencia",
        "decreased appetite" => "Pérdida de apetito",
        t => t,
    }.to_string()
}

#[component]
pub fn QuickLinks(set_query: WriteSignal<String>) -> impl IntoView {
    let drugs = vec!["Aspirina", "Ibuprofeno", "Paracetamol", "Metformina", "Amoxicilina"];
    
    view! {
        <div class="mt-4">
            <p class="text-xs font-semibold text-slate-400 uppercase tracking-wider mb-2">"Consultas frecuentes:"</p>
            <div class="flex flex-wrap gap-2">
                {drugs.into_iter().map(|drug| {
                    view! {
                        <button 
                            on:click=move |_| set_query.set(drug.to_string())
                            class="px-3 py-1.5 bg-slate-100 hover:bg-primary hover:text-white text-slate-600 text-xs font-medium rounded-full transition-all duration-200"
                        >
                            {drug}
                        </button>
                    }
                }).collect_view()}
            </div>
        </div>
    }
}

#[component]
pub fn ReactionsMonitor(query: ReadSignal<String>) -> impl IntoView {
    let reactions_resource = create_resource(
        move || query.get(),
        |q| async move { fetch_adverse_reactions(&q).await }
    );

    view! {
        <div class="transition-opacity duration-300">
            {move || {
                let q = query.get();
                if q.is_empty() {
                    view! {
                        <div class="flex flex-col items-center justify-center py-12 text-center space-y-3 opacity-60">
                            <svg class="w-12 h-12 text-slate-300" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                                <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M21 21l-6-6m2-5a7 7 0 11-14 0 7 7 0 0114 0z" />
                            </svg>
                            <p class="text-slate-500 font-medium">"Ingresa un fármaco para iniciar el análisis"</p>
                        </div>
                    }.into_view()
                } else {
                    view! {
                        <Suspense fallback=|| view! { 
                            <div class="flex justify-center items-center py-12">
                                <div class="animate-spin rounded-full h-8 w-8 border-b-2 border-primary"></div>
                                <span class="ml-3 text-slate-500">"Buscando datos oficiales..."</span>
                            </div> 
                        }>
                            {move || match reactions_resource.get() {
                                None => view! { <div></div> }.into_view(),
                                Some(Ok(data)) => {
                                    if data.is_empty() {
                                        view! { <div class="text-slate-500 text-center py-8 bg-slate-50 rounded-lg border border-slate-200">"No se encontraron registros para \"" {query.get()} "\""</div> }.into_view()
                                    } else {
                                        view! {
                                            <div class="overflow-x-auto rounded-lg border border-slate-200 shadow-sm">
                                                <table class="min-w-full divide-y divide-slate-200">
                                                    <thead class="bg-slate-100">
                                                        <tr>
                                                            <th scope="col" class="px-6 py-3 text-left text-xs font-semibold text-slate-600 uppercase tracking-wider">"Reacción Médica"</th>
                                                            <th scope="col" class="px-6 py-3 text-left text-xs font-semibold text-slate-600 uppercase tracking-wider">"Casos Reportados"</th>
                                                        </tr>
                                                    </thead>
                                                    <tbody class="bg-white divide-y divide-slate-100">
                                                        {data.into_iter().map(|item| {
                                                            let translated = translate_reaction(&item.term);
                                                            view! {
                                                                <tr class="hover:bg-slate-50 transition-colors duration-150">
                                                                    <td class="px-6 py-3.5 whitespace-nowrap text-sm font-medium text-slate-800 capitalize">{translated}</td>
                                                                    <td class="px-6 py-3.5 whitespace-nowrap text-sm text-slate-500">
                                                                        <span class="inline-flex items-center px-2.5 py-1 rounded-full text-xs font-bold bg-slate-100 text-slate-700">
                                                                            {item.count}
                                                                        </span>
                                                                    </td>
                                                                </tr>
                                                            }
                                                        }).collect_view()}
                                                    </tbody>
                                                </table>
                                            </div>
                                        }.into_view()
                                    }
                                },
                                Some(Err(e)) => view! {
                                    <div class="bg-red-50 text-danger p-4 rounded-md text-sm border border-red-200 flex items-center">
                                        <svg class="w-5 h-5 mr-2" fill="currentColor" viewBox="0 0 20 20"><path fill-rule="evenodd" d="M18 10a8 8 0 11-16 0 8 8 0 0116 0zm-7 4a1 1 0 11-2 0 1 1 0 012 0zm-1-9a1 1 0 00-1 1v4a1 1 0 102 0V6a1 1 0 00-1-1z" clip-rule="evenodd"></path></svg>
                                        {e}
                                    </div>
                                }.into_view()
                            }}
                        </Suspense>
                    }.into_view()
                }
            }}
        </div>
    }
}

#[component]
pub fn RiskVisualization(query: ReadSignal<String>) -> impl IntoView {
    let reactions_resource = create_resource(
        move || query.get(),
        |q| async move { fetch_adverse_reactions(&q).await }
    );

    view! {
        <div class="mt-2">
            <Suspense fallback=|| view! { <div class="text-slate-400 text-sm animate-pulse">"Buscando datos oficiales..."</div> }>
                {move || match reactions_resource.get() {
                    Some(Ok(data)) if !data.is_empty() => {
                        let max_count = data.iter().map(|d| d.count).max().unwrap_or(1) as f64;
                        
                        view! {
                            <div class="space-y-5">
                                {data.into_iter().take(5).map(|item| {
                                    let percentage = (item.count as f64 / max_count) * 100.0;
                                    let color_class = if percentage > 75.0 {
                                        "bg-danger"
                                    } else if percentage > 40.0 {
                                        "bg-warning"
                                    } else {
                                        "bg-primary"
                                    };
                                    let translated = translate_reaction(&item.term);
                                    
                                    view! {
                                        <div class="group">
                                            <div class="flex justify-between text-sm mb-1.5">
                                                <span class="font-medium text-slate-700 capitalize">{translated}</span>
                                                <span class="text-slate-600 font-semibold">{item.count}</span>
                                            </div>
                                            <div class="w-full bg-slate-100 rounded-full h-3 overflow-hidden shadow-inner">
                                                <div class=format!("{} h-3 rounded-full transition-all duration-1000 ease-out shadow-sm group-hover:brightness-110", color_class) style=format!("width: {}%", percentage)></div>
                                            </div>
                                        </div>
                                    }
                                }).collect_view()}
                            </div>
                        }.into_view()
                    },
                    _ => view! { <div class="text-slate-400 text-sm italic bg-slate-50 p-4 rounded-lg border border-slate-100 text-center">"Visualización no disponible sin datos."</div> }.into_view()
                }}
            </Suspense>
        </div>
    }
}

#[component]
pub fn RecallsPanel(query: ReadSignal<String>) -> impl IntoView {
    let recalls_resource = create_resource(
        move || query.get(),
        |q| async move { fetch_recent_recalls(&q).await }
    );

    view! {
        <div class="h-full">
            {move || {
                let q = query.get();
                if q.is_empty() {
                    view! {
                        <div class="flex flex-col items-center justify-center py-12 text-center opacity-60">
                            <p class="text-slate-500 text-sm">"Ingresa un fármaco para ver alertas"</p>
                        </div>
                    }.into_view()
                } else {
                    view! {
                        <Suspense fallback=|| view! { 
                            <div class="flex flex-col space-y-4">
                                <div class="h-24 bg-slate-100 rounded-lg animate-pulse"></div>
                                <div class="h-24 bg-slate-100 rounded-lg animate-pulse"></div>
                            </div> 
                        }>
                            {move || match recalls_resource.get() {
                                None => view! { <div></div> }.into_view(),
                                Some(Ok(data)) => {
                                    if data.is_empty() {
                                        view! { <div class="text-slate-500 text-sm p-4 bg-slate-50 rounded-lg border border-slate-200">"No hay alertas recientes para \"" {query.get()} "\""</div> }.into_view()
                                    } else {
                                        view! {
                                            <div class="space-y-4">
                                                {data.into_iter().map(|item| {
                                                    view! {
                                                        <div class="p-4 rounded-xl bg-white border border-red-100 shadow-sm transition-all hover:-translate-y-1 hover:shadow-md hover:border-red-200 duration-200 relative overflow-hidden group">
                                                            <div class="absolute top-0 left-0 w-1 h-full bg-danger opacity-80 group-hover:opacity-100 transition-opacity"></div>
                                                            <div class="pl-2">
                                                                <div class="flex justify-between items-start mb-2">
                                                                    <h3 class="text-sm font-bold text-slate-800 line-clamp-2 leading-snug">{item.product_description}</h3>
                                                                </div>
                                                                <div class="text-xs text-slate-500 mb-2 font-medium uppercase tracking-wider text-ellipsis overflow-hidden">
                                                                    {item.recalling_firm}
                                                                </div>
                                                                <p class="text-xs text-slate-600 line-clamp-3 mb-3 bg-red-50/50 p-2 rounded border border-red-50">
                                                                    <span class="font-semibold text-danger">"Motivo: "</span> {item.reason_for_recall}
                                                                </p>
                                                                <div class="flex justify-between items-center text-xs mt-2 pt-2 border-t border-slate-100">
                                                                    <span class="px-2.5 py-1 bg-red-100 text-red-700 rounded-md font-bold uppercase tracking-wider" style="font-size: 0.65rem;">
                                                                        {match item.status.as_str() {
                                                                            "Ongoing" => "En Curso".to_string(),
                                                                            "Completed" => "Completado".to_string(),
                                                                            "Terminated" => "Terminado".to_string(),
                                                                            "Pending" => "Pendiente".to_string(),
                                                                            s => s.to_string(),
                                                                        }}
                                                                    </span>
                                                                    <span class="text-slate-400 font-medium flex items-center">
                                                                        <svg class="w-3.5 h-3.5 mr-1" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M8 7V3m8 4V3m-9 8h10M5 21h14a2 2 0 002-2V7a2 2 0 00-2-2H5a2 2 0 00-2 2v12a2 2 0 002 2z"></path></svg>
                                                                        {
                                                                            let date = item.recall_initiation_date;
                                                                            if date.len() == 8 {
                                                                                format!("{}/{}/{}", &date[0..4], &date[4..6], &date[6..8])
                                                                            } else {
                                                                                date
                                                                            }
                                                                        }
                                                                    </span>
                                                                </div>
                                                            </div>
                                                        </div>
                                                    }
                                                }).collect_view()}
                                            </div>
                                        }.into_view()
                                    }
                                },
                                Some(Err(e)) => view! {
                                    <div class="text-danger text-sm p-4 bg-red-50 rounded-lg border border-red-200">
                                        "No se pudieron cargar las alertas: " {e}
                                    </div>
                                }.into_view()
                            }}
                        </Suspense>
                    }.into_view()
                }
            }}
        </div>
    }
}
