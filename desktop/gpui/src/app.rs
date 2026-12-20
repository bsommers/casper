use crate::backend::{CasperClient, FactItem, GenerateRequest};
use crate::theme::ThemeMode;
use gpui::{div, prelude::*, px, Context, SharedString, Window};
use std::fs;
use std::path::PathBuf;

const EXAMPLE_NOTES: &str = "\
Status: Core release candidate passed 100% of local verification gates.\n\
Progress: Shipped deterministic fact planner, strict loopback web server, and native GPUI client.\n\
Metric: End-to-end draft generation completed in 42 ms with 98.4% test coverage.\n\
Risk: Cross-platform packaging scripts require verification on macOS and Windows runners.\n\
Next step: Run final release smoke checks and publish signed desktop bundles.\n\
Ask: Approve v0.1.0 release tag by Friday afternoon.";

/// Native GPU-accelerated GPUI application state for Casper.
pub struct CasperApp {
    client: CasperClient,
    theme: ThemeMode,

    structures: Vec<String>,
    modalities: Vec<String>,
    source_personas: Vec<String>,
    target_personas: Vec<String>,
    authors: Vec<Option<String>>,
    backends: Vec<String>,

    structure_idx: usize,
    modality_idx: usize,
    source_idx: usize,
    target_idx: usize,
    author_idx: usize,
    backend_idx: usize,

    backend_statuses: Vec<(String, bool, String)>,
    notes: String,
    extracted_facts: Vec<FactItem>,
    draft_text: String,
    validation_ok: Option<bool>,
    persona_score: Option<f64>,
    voice_score: Option<f64>,
    backend_used: String,
    status_message: String,
    error_message: Option<String>,
}

impl CasperApp {
    pub fn new(client: CasperClient) -> Self {
        let mut app = Self {
            client,
            theme: ThemeMode::Ghost,
            structures: vec![
                "status_update".to_string(),
                "decision_memo".to_string(),
                "technical_article".to_string(),
            ],
            modalities: vec![
                "slack".to_string(),
                "email".to_string(),
                "memo".to_string(),
                "article".to_string(),
                "plain".to_string(),
            ],
            source_personas: vec![
                "tech_lead".to_string(),
                "developer".to_string(),
                "analyst".to_string(),
                "product_owner".to_string(),
                "project_manager".to_string(),
            ],
            target_personas: vec![
                "management".to_string(),
                "executive".to_string(),
                "engineering".to_string(),
                "product_owner".to_string(),
                "customer".to_string(),
            ],
            authors: vec![None],
            backends: vec![
                "rules".to_string(),
                "claude".to_string(),
                "agy".to_string(),
            ],
            structure_idx: 0,
            modality_idx: 2, // default: memo
            source_idx: 0,
            target_idx: 0,
            author_idx: 0,
            backend_idx: 0,
            backend_statuses: vec![
                ("rules".to_string(), true, "builtin".to_string()),
                ("claude".to_string(), false, "checking".to_string()),
                ("agy".to_string(), false, "checking".to_string()),
            ],
            notes: EXAMPLE_NOTES.to_string(),
            extracted_facts: Vec::new(),
            draft_text: String::new(),
            validation_ok: None,
            persona_score: None,
            voice_score: None,
            backend_used: "rules".to_string(),
            status_message: "Connected to local Casper engine.".to_string(),
            error_message: None,
        };
        app.refresh_metadata();
        app
    }

    fn refresh_metadata(&mut self) {
        match self.client.fetch_options() {
            Ok(opts) => {
                if !opts.structures.is_empty() {
                    self.structures = opts.structures.into_iter().map(|s| s.id).collect();
                    self.structure_idx = self
                        .structures
                        .iter()
                        .position(|s| s == "status_update")
                        .unwrap_or(0);
                }
                if !opts.modalities.is_empty() {
                    self.modalities = opts.modalities.into_iter().map(|m| m.id).collect();
                    self.modality_idx = self
                        .modalities
                        .iter()
                        .position(|m| m == "memo")
                        .unwrap_or(0);
                }
                if !opts.personas.source.is_empty() {
                    self.source_personas = opts.personas.source.into_iter().map(|p| p.id).collect();
                    self.source_idx = self
                        .source_personas
                        .iter()
                        .position(|p| p == "tech_lead")
                        .unwrap_or(0);
                }
                if !opts.personas.target.is_empty() {
                    self.target_personas = opts.personas.target.into_iter().map(|p| p.id).collect();
                    self.target_idx = self
                        .target_personas
                        .iter()
                        .position(|p| p == "management")
                        .unwrap_or(0);
                }
                let mut authors = vec![None];
                for author in opts.authors {
                    authors.push(Some(author.id));
                }
                self.authors = authors;
                self.author_idx = if self.authors.len() > 1 { 1 } else { 0 };
                if !opts.backends.is_empty() {
                    self.backends = opts.backends;
                    self.backend_idx = 0;
                }
                self.error_message = None;
            }
            Err(err) => {
                self.error_message = Some(format!("Options load failed: {err}"));
            }
        }

        if let Ok(status) = self.client.fetch_backend_status() {
            let mut entries = Vec::new();
            for key in ["rules", "claude", "agy"] {
                if let Some(info) = status.backends.get(key) {
                    let detail = info
                        .version
                        .clone()
                        .or_else(|| info.reason.clone())
                        .unwrap_or_else(|| if info.available { "ready" } else { "offline" }.to_string());
                    entries.push((info.backend.clone(), info.available, detail));
                }
            }
            if !entries.is_empty() {
                self.backend_statuses = entries;
            }
        }
    }

    fn current_structure(&self) -> String {
        self.structures
            .get(self.structure_idx)
            .cloned()
            .unwrap_or_else(|| "status_update".to_string())
    }

    fn current_modality(&self) -> String {
        self.modalities
            .get(self.modality_idx)
            .cloned()
            .unwrap_or_else(|| "memo".to_string())
    }

    fn current_source(&self) -> String {
        self.source_personas
            .get(self.source_idx)
            .cloned()
            .unwrap_or_else(|| "tech_lead".to_string())
    }

    fn current_target(&self) -> String {
        self.target_personas
            .get(self.target_idx)
            .cloned()
            .unwrap_or_else(|| "management".to_string())
    }

    fn current_author(&self) -> Option<String> {
        self.authors.get(self.author_idx).cloned().flatten()
    }

    fn current_backend(&self) -> String {
        self.backends
            .get(self.backend_idx)
            .cloned()
            .unwrap_or_else(|| "rules".to_string())
    }

    fn load_example_notes(&mut self) {
        self.notes = EXAMPLE_NOTES.to_string();
        self.error_message = None;
        self.status_message = "Loaded example engineering notes.".to_string();
    }

    fn inspect_facts(&mut self) {
        match self.client.extract_facts(&self.notes) {
            Ok(resp) => {
                let count = resp.facts.len();
                self.extracted_facts = resp.facts;
                self.error_message = None;
                self.status_message = format!("Extracted {count} structured facts.");
            }
            Err(err) => {
                self.error_message = Some(format!("Fact extraction failed: {err}"));
            }
        }
    }

    fn generate_draft(&mut self) {
        let req = GenerateRequest {
            structure: self.current_structure(),
            modality: self.current_modality(),
            source: self.current_source(),
            target: self.current_target(),
            notes: self.notes.clone(),
            author: self.current_author(),
            backend: self.current_backend(),
            seed: 0,
            fallback: true,
        };
        match self.client.generate_draft(&req) {
            Ok(resp) => {
                self.draft_text = resp.text;
                self.validation_ok = Some(resp.validation.ok);
                self.persona_score = Some(resp.validation.persona_score);
                self.voice_score = resp.validation.voice_report.map(|v| v.overall);
                self.backend_used = resp.backend.used;
                self.extracted_facts = resp.facts;
                self.error_message = None;
                self.status_message = format!(
                    "Draft generated via {} ({} facts).",
                    self.backend_used,
                    self.extracted_facts.len()
                );
            }
            Err(err) => {
                self.error_message = Some(format!("Draft generation failed: {err}"));
            }
        }
    }

    fn export_format(&mut self, fmt: &str) {
        if self.draft_text.trim().is_empty() {
            self.error_message = Some("Generate a draft before exporting.".to_string());
            return;
        }
        let title = format!("Casper {} ({})", self.current_structure(), self.current_modality());
        match self
            .client
            .export_draft(fmt, &self.draft_text, Some(&title))
        {
            Ok(bytes) => {
                let out_dir = PathBuf::from("output");
                if let Err(e) = fs::create_dir_all(&out_dir) {
                    self.error_message = Some(format!("Failed to create output directory: {e}"));
                    return;
                }
                let out_path = out_dir.join(format!("casper-gpui-draft.{fmt}"));
                match fs::write(&out_path, &bytes) {
                    Ok(()) => {
                        self.error_message = None;
                        self.status_message = format!(
                            "Exported {} ({} bytes).",
                            out_path.display(),
                            bytes.len()
                        );
                    }
                    Err(e) => {
                        self.error_message = Some(format!("Failed to write export file: {e}"));
                    }
                }
            }
            Err(err) => {
                self.error_message = Some(format!("Export .{fmt} failed: {err}"));
            }
        }
    }
}

fn cycle_index(idx: &mut usize, len: usize) {
    if len > 0 {
        *idx = (*idx + 1) % len;
    }
}

impl Render for CasperApp {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = self.theme.colors();

        let structure_val = self.current_structure();
        let modality_val = self.current_modality();
        let source_val = self.current_source();
        let target_val = self.current_target();
        let author_val = self
            .current_author()
            .unwrap_or_else(|| "(none)".to_string());
        let backend_val = self.current_backend();

        let validation_label = match self.validation_ok {
            Some(true) => "Validation: PASS",
            Some(false) => "Validation: FAIL",
            None => "Validation: —",
        };
        let validation_color = match self.validation_ok {
            Some(true) => c.success,
            Some(false) => c.danger,
            None => c.text_muted,
        };
        let persona_label = match self.persona_score {
            Some(s) => format!("Persona: {s:.1}"),
            None => "Persona: —".to_string(),
        };
        let voice_label = match self.voice_score {
            Some(s) => format!("Voice: {s:.1}"),
            None => "Voice: —".to_string(),
        };
        let backend_used_label = format!("Backend: {}", self.backend_used);

        let mut backend_badges = div().flex().items_center().gap_2();
        for (name, available, _) in &self.backend_statuses {
            let dot_color = if *available { c.success } else { c.warning };
            backend_badges = backend_badges.child(
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .px_2()
                    .py_1()
                    .rounded_md()
                    .bg(c.card_elevated)
                    .border_1()
                    .border_color(c.border)
                    .text_xs()
                    .text_color(c.text)
                    .child(div().size_2().rounded_full().bg(dot_color))
                    .child(format!(
                        "{}: {}",
                        name,
                        if *available { "ready" } else { "off" }
                    )),
            );
        }

        let topbar = div()
            .flex()
            .items_center()
            .justify_between()
            .px_5()
            .py_3()
            .bg(c.card)
            .border_b_1()
            .border_color(c.border)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(
                        div()
                            .text_lg()
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(c.text)
                            .child("Casper — Native GPUI"),
                    )
                    .child(
                        div()
                            .px_2()
                            .py_1()
                            .rounded_md()
                            .bg(c.badge_bg)
                            .border_1()
                            .border_color(c.highlight)
                            .text_xs()
                            .text_color(c.highlight)
                            .child(format!("Localhost 127.0.0.1:{}", self.client.port())),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(backend_badges)
                    .child(
                        div()
                            .id("btn-theme-toggle")
                            .px_3()
                            .py_1()
                            .rounded_md()
                            .bg(c.button_bg)
                            .hover(|s| s.bg(c.button_hover))
                            .border_1()
                            .border_color(c.accent_border)
                            .cursor_pointer()
                            .text_xs()
                            .text_color(c.text)
                            .child(self.theme.label())
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.theme = this.theme.toggle();
                                cx.notify();
                            })),
                    ),
            );

        let selector_button = |id: &'static str, label: &'static str, value: String| {
            div()
                .id(SharedString::from(id))
                .flex()
                .items_center()
                .justify_between()
                .w_full()
                .px_3()
                .py_2()
                .rounded_md()
                .bg(c.card_elevated)
                .hover(|s| s.bg(c.button_hover))
                .border_1()
                .border_color(c.border)
                .cursor_pointer()
                .child(div().text_xs().text_color(c.text_muted).child(label))
                .child(
                    div()
                        .text_sm()
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(c.accent)
                        .child(value),
                )
        };

        let left_col = div()
            .flex()
            .flex_col()
            .w(px(440.0))
            .flex_shrink_0()
            .gap_3()
            .p_4()
            .rounded_lg()
            .bg(c.card)
            .border_1()
            .border_color(c.border)
            .child(
                div()
                    .text_sm()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(c.text)
                    .child("Brief Controls (click to cycle)"),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        selector_button("sel-structure", "Structure", structure_val).on_click(
                            cx.listener(|this, _, _, cx| {
                                cycle_index(&mut this.structure_idx, this.structures.len());
                                cx.notify();
                            }),
                        ),
                    )
                    .child(
                        selector_button("sel-modality", "Modality", modality_val).on_click(
                            cx.listener(|this, _, _, cx| {
                                cycle_index(&mut this.modality_idx, this.modalities.len());
                                cx.notify();
                            }),
                        ),
                    )
                    .child(
                        selector_button("sel-source", "Source Persona", source_val).on_click(
                            cx.listener(|this, _, _, cx| {
                                cycle_index(&mut this.source_idx, this.source_personas.len());
                                cx.notify();
                            }),
                        ),
                    )
                    .child(
                        selector_button("sel-target", "Target Persona", target_val).on_click(
                            cx.listener(|this, _, _, cx| {
                                cycle_index(&mut this.target_idx, this.target_personas.len());
                                cx.notify();
                            }),
                        ),
                    )
                    .child(
                        selector_button("sel-author", "Author Voice", author_val).on_click(
                            cx.listener(|this, _, _, cx| {
                                cycle_index(&mut this.author_idx, this.authors.len());
                                cx.notify();
                            }),
                        ),
                    )
                    .child(
                        selector_button("sel-backend", "Backend", backend_val).on_click(
                            cx.listener(|this, _, _, cx| {
                                cycle_index(&mut this.backend_idx, this.backends.len());
                                cx.notify();
                            }),
                        ),
                    ),
            )
            .child(
                div()
                    .text_xs()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(c.text_muted)
                    .child("Source Notes Preview"),
            )
            .child(
                div()
                    .id("notes-preview")
                    .flex_1()
                    .min_h(px(140.0))
                    .p_3()
                    .rounded_md()
                    .bg(c.bg)
                    .border_1()
                    .border_color(c.border)
                    .overflow_scroll()
                    .text_xs()
                    .text_color(c.text)
                    .child(self.notes.clone()),
            )
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(
                        div()
                            .id("btn-load-example")
                            .flex_1()
                            .px_3()
                            .py_2()
                            .rounded_md()
                            .bg(c.button_bg)
                            .hover(|s| s.bg(c.button_hover))
                            .border_1()
                            .border_color(c.border)
                            .cursor_pointer()
                            .text_xs()
                            .text_color(c.text)
                            .child("Load Example Notes")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.load_example_notes();
                                cx.notify();
                            })),
                    )
                    .child(
                        div()
                            .id("btn-inspect-facts")
                            .flex_1()
                            .px_3()
                            .py_2()
                            .rounded_md()
                            .bg(c.button_bg)
                            .hover(|s| s.bg(c.button_hover))
                            .border_1()
                            .border_color(c.border)
                            .cursor_pointer()
                            .text_xs()
                            .text_color(c.text)
                            .child("Inspect Facts")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.inspect_facts();
                                cx.notify();
                            })),
                    ),
            )
            .child(
                div()
                    .id("btn-generate-draft")
                    .w_full()
                    .px_4()
                    .py_2()
                    .rounded_md()
                    .bg(c.primary_bg)
                    .hover(|s| s.opacity(0.9))
                    .cursor_pointer()
                    .flex()
                    .justify_center()
                    .text_sm()
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_color(c.primary_text)
                    .child("Generate Draft")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.generate_draft();
                        cx.notify();
                    })),
            );

        let mut facts_list = div()
            .id("facts-list")
            .h(px(140.0))
            .p_3()
            .rounded_md()
            .bg(c.bg)
            .border_1()
            .border_color(c.border)
            .overflow_scroll()
            .flex()
            .flex_col()
            .gap_1();

        if self.extracted_facts.is_empty() {
            facts_list = facts_list.child(
                div()
                    .text_xs()
                    .text_color(c.text_muted)
                    .child("No facts extracted yet. Click 'Inspect Facts' or 'Generate Draft'."),
            );
        } else {
            for fact in &self.extracted_facts {
                facts_list = facts_list.child(
                    div()
                        .text_xs()
                        .text_color(c.text)
                        .child(format!("[{}] ({}) {}", fact.id, fact.kind, fact.text)),
                );
            }
        }

        let draft_display = if self.draft_text.is_empty() {
            "Click 'Generate Draft' to synthesize a grounded, validated Casper draft.".to_string()
        } else {
            self.draft_text.clone()
        };

        let status_banner = if let Some(err) = &self.error_message {
            div()
                .px_3()
                .py_2()
                .rounded_md()
                .bg(c.card_elevated)
                .border_1()
                .border_color(c.danger)
                .text_xs()
                .text_color(c.danger)
                .child(err.clone())
        } else {
            div()
                .px_3()
                .py_2()
                .rounded_md()
                .bg(c.card_elevated)
                .border_1()
                .border_color(c.border)
                .text_xs()
                .text_color(c.text_muted)
                .child(self.status_message.clone())
        };

        let right_col = div()
            .flex()
            .flex_col()
            .flex_1()
            .gap_3()
            .p_4()
            .rounded_lg()
            .bg(c.card)
            .border_1()
            .border_color(c.border)
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_2()
                    .child(
                        div()
                            .px_2()
                            .py_1()
                            .rounded_md()
                            .bg(c.card_elevated)
                            .border_1()
                            .border_color(validation_color)
                            .text_xs()
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(validation_color)
                            .child(validation_label),
                    )
                    .child(
                        div()
                            .px_2()
                            .py_1()
                            .rounded_md()
                            .bg(c.card_elevated)
                            .border_1()
                            .border_color(c.border)
                            .text_xs()
                            .text_color(c.text)
                            .child(persona_label),
                    )
                    .child(
                        div()
                            .px_2()
                            .py_1()
                            .rounded_md()
                            .bg(c.card_elevated)
                            .border_1()
                            .border_color(c.border)
                            .text_xs()
                            .text_color(c.text)
                            .child(voice_label),
                    )
                    .child(
                        div()
                            .px_2()
                            .py_1()
                            .rounded_md()
                            .bg(c.badge_bg)
                            .border_1()
                            .border_color(c.highlight)
                            .text_xs()
                            .text_color(c.highlight)
                            .child(backend_used_label),
                    ),
            )
            .child(
                div()
                    .text_xs()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(c.text_muted)
                    .child("Generated Draft"),
            )
            .child(
                div()
                    .id("draft-output")
                    .flex_1()
                    .min_h(px(220.0))
                    .p_3()
                    .rounded_md()
                    .bg(c.bg)
                    .border_1()
                    .border_color(c.border)
                    .overflow_scroll()
                    .text_sm()
                    .text_color(c.text)
                    .child(draft_display),
            )
            .child(
                div()
                    .text_xs()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(c.text_muted)
                    .child(format!("Extracted Facts ({})", self.extracted_facts.len())),
            )
            .child(facts_list)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .id("btn-export-md")
                            .px_3()
                            .py_2()
                            .rounded_md()
                            .bg(c.button_bg)
                            .hover(|s| s.bg(c.button_hover))
                            .border_1()
                            .border_color(c.border)
                            .cursor_pointer()
                            .text_xs()
                            .text_color(c.text)
                            .child("Export .md")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.export_format("md");
                                cx.notify();
                            })),
                    )
                    .child(
                        div()
                            .id("btn-export-pdf")
                            .px_3()
                            .py_2()
                            .rounded_md()
                            .bg(c.button_bg)
                            .hover(|s| s.bg(c.button_hover))
                            .border_1()
                            .border_color(c.border)
                            .cursor_pointer()
                            .text_xs()
                            .text_color(c.text)
                            .child("Export .pdf")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.export_format("pdf");
                                cx.notify();
                            })),
                    )
                    .child(
                        div()
                            .id("btn-export-docx")
                            .px_3()
                            .py_2()
                            .rounded_md()
                            .bg(c.button_bg)
                            .hover(|s| s.bg(c.button_hover))
                            .border_1()
                            .border_color(c.border)
                            .cursor_pointer()
                            .text_xs()
                            .text_color(c.text)
                            .child("Export .docx")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.export_format("docx");
                                cx.notify();
                            })),
                    )
                    .child(div().flex_1().child(status_banner)),
            );

        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(c.bg)
            .text_color(c.text)
            .child(topbar)
            .child(
                div()
                    .flex()
                    .flex_1()
                    .gap_4()
                    .p_4()
                    .child(left_col)
                    .child(right_col),
            )
    }
}
