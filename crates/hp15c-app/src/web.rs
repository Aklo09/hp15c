//! Starts the app in a browser page (`index.html`).

use crate::app::App;
use eframe::wasm_bindgen::JsCast as _;
use eframe::web_sys::{Document, HtmlCanvasElement, window};

/// The id of the canvas in `index.html` that the app draws on.
const CANVAS_ID: &str = "calculator";
/// The id of the element in `index.html` that shows `Loading…` until the app runs.
const STATUS_ID: &str = "status";

/// Runs the app on the page's canvas and removes the loading text. If the app cannot
/// start, the page says why instead.
pub fn start() {
    let Some(document) = window().and_then(|w| w.document()) else {
        return;
    };
    wasm_bindgen_futures::spawn_local(async move {
        let result = run(&document).await;
        let Some(status) = document.get_element_by_id(STATUS_ID) else {
            return;
        };
        match result {
            Ok(()) => status.remove(),
            Err(reason) => {
                status.set_text_content(Some(&format!("The calculator cannot start: {reason}")));
            }
        }
    });
}

async fn run(document: &Document) -> Result<(), String> {
    let canvas = document
        .get_element_by_id(CANVAS_ID)
        .and_then(|e| e.dyn_into::<HtmlCanvasElement>().ok())
        .ok_or("the page has no canvas for it")?;
    eframe::WebRunner::new()
        .start(
            canvas,
            eframe::WebOptions::default(),
            Box::new(|cc| Ok(Box::new(App::new(cc)))),
        )
        .await
        .map_err(|e| e.as_string().unwrap_or_else(|| format!("{e:?}")))
}
