# FDA Safety Guard

Buscador de alertas sanitarias que consulta la API pública de openFDA en tiempo real. Permite rastrear reacciones adversas, retiros (recalls) y visualizar riesgos por fármaco a través de una interfaz ligera construida en Rust (Leptos) y estilos con Tailwind CSS.

## Descripción breve

FDA Safety Guard consulta los endpoints públicos de openFDA para ofrecer: búsqueda de fármacos, monitor de reacciones adversas, visualización de riesgos (indicadores relativos) y panel de alertas/retiradas recientes. Es una aplicación cliente (WASM) orientada a consultas rápidas y visualización de datos oficiales.

## Arquitectura

Estructura principal (raíz del repo):

- Cargo.toml / Trunk.toml / target* / target_cli* — configuración y artefactos de compilación.
- index.html — punto de entrada estático para la app WASM.
- input.css / tailwind.config.js — configuración de estilos (Tailwind).
- src/
  - main.rs — arranque de la aplicación, inicializa logging y monta el componente App.
  - app.rs — componente raíz (UI general: header, layout, footer) y estado global (query).
  - api.rs — funciones que consumen la API de openFDA (fetch_adverse_reactions, fetch_recent_recalls, fetch_drug_suggestions). Define modelos de respuesta (serde).
  - components.rs — componentes UI (Searchbar, QuickLinks, ReactionsMonitor, RiskVisualization, RecallsPanel). Manejan recursos asincrónicos y renderizado condicionado.

Nota: los directorios `dist`, `target` y `target_cli` contienen artefactos de compilación/producción.

## Lenguajes de programación usados

- Rust (aplicación cliente WASM con Leptos).
- Archivos de configuración y estilos (JavaScript: configuración de Tailwind, CSS).

## Tecnologías usadas (front-end / cliente)

- Leptos: framework UI en Rust para renderizado en WASM (CSR - client-side rendering).
- Trunk: herramienta para compilar y servir la app WASM en desarrollo/producción.
- Tailwind CSS: sistema de utilidades para estilos (configurado en tailwind.config.js e input.css).
- gloo-net / reqwest / wasm-bindgen: librerías para llamadas HTTP desde WASM y bindings.
- Console logging / panic hooks para debugging en navegador.

## API utilizada

- openFDA (API pública de la U.S. Food and Drug Administration)
  - Base: https://api.fda.gov/drug
  - Endpoints usados en el código:
    - /event.json — para reacciones adversas y sugerencias de fármacos
    - /enforcement.json — para recalls / retiros
  - Documentación: https://open.fda.gov/apis/

## Flujo de la aplicación (resumen)

1. El usuario escribe o selecciona el nombre de un fármaco en la barra de búsqueda.
2. Se realizan peticiones a openFDA para: sugerencias (autocomplete), conteo de reacciones adversas y recalls recientes.
3. Los componentes renderizan los resultados: tabla de reacciones más frecuentes, barras de riesgo relativas y tarjetas con alertas/recalls.
4. Errores y casos sin datos se manejan mostrando mensajes amigables en la UI.

## Comandos para ejecutar localmente

Requisitos previos: Rust (stable), acceso a internet, y opcionalmente Node.js si se quiere procesar Tailwind localmente.

1. Instalar target WASM y Trunk (si no están instalados):

   ```bash
   rustup update
   rustup target add wasm32-unknown-unknown
   cargo install trunk --locked
   ```

2. (Opcional) Si quieres compilar y procesar Tailwind con Node.js:

   ```bash
   # instalar dependencias de tailwind (una sola vez)
   npm install -D tailwindcss postcss autoprefixer
   # modo desarrollo (ejemplo):
   npx tailwindcss -i ./input.css -o ./dist/output.css --watch
   ```

3. Ejecutar la app en modo desarrollo (sirve la app y recompila on change):

   ```bash
   trunk serve --open
   ```

4. Para construir artefacto de producción:

   ```bash
   trunk build --release
   ```

El comando `trunk serve` compila el proyecto a WASM y sirve `index.html` en un servidor local (por defecto en http://127.0.0.1:8080).

## Librerías / dependencias principales

Listado resumido desde Cargo.toml (dependencias Rust relevantes):

- leptos
- serde, serde_json
- reqwest (configurado sin features por defecto)
- gloo-net
- wasm-bindgen
- console_error_panic_hook
- console_log, log
- anyhow

Herramientas de desarrollo
- trunk (build / serve WASM)
- tailwindcss (opcional, para procesar estilos si no se usan CDN/estilos precompilados)

## Consideraciones y recomendaciones

- Esta aplicación es un cliente que consulta datos públicos de openFDA. No debe usarse como asesoramiento médico.
- Si planeas desplegar en producción, considera cachear respuestas y respetar los límites de la API de openFDA.
- Para debugging en navegador habilita la consola (console_log está configurada en nivel Debug).
- Si quieres extender las consultas (más filtros, paging o internacionalización), revisa `src/api.rs` y los componentes en `src/components.rs`.

---

Si quieres, puedo:
- Añadir badges (build, license) al README.
- Incluir instrucciones de despliegue en Netlify / Vercel / GitHub Pages (si prefieres).
- Crear un archivo LICENSE si lo necesitas.

