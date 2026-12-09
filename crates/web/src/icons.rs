use leptos::prelude::*;

#[derive(Clone, Copy)]
pub enum Glyph {
    ArrowDown,
    ArrowLeft,
    ArrowRight,
    Check,
    ChevronLeft,
    ChevronRight,
    Clock,
    Download,
    FileCode,
    FileImage,
    FileText,
    Folder,
    House,
    LayoutGrid,
    List,
    Minus,
    PanelLeft,
    Plus,
    RefreshCw,
    Search,
    Star,
    SunMoon,
    Trash2,
    Upload,
    X,
}

#[component]
pub fn Icon(name: Glyph) -> impl IntoView {
    // SVG children copied from lucide-static 1.89.0. See assets/lucide-license.txt.
    let (name, artwork) = match name {
        Glyph::ArrowDown => (
            "arrow-down",
            r#"<path d="M12 5v14" />
                <path d="m19 12-7 7-7-7" />"#,
        ),
        Glyph::ArrowLeft => (
            "arrow-left",
            r#"<path d="m12 19-7-7 7-7" />
                <path d="M19 12H5" />"#,
        ),
        Glyph::ArrowRight => (
            "arrow-right",
            r#"<path d="M5 12h14" />
                <path d="m12 5 7 7-7 7" />"#,
        ),
        Glyph::Check => ("check", r#"<path d="M20 6 9 17l-5-5" />"#),
        Glyph::ChevronLeft => ("chevron-left", r#"<path d="m15 18-6-6 6-6" />"#),
        Glyph::ChevronRight => ("chevron-right", r#"<path d="m9 18 6-6-6-6" />"#),
        Glyph::Clock => (
            "clock",
            r#"<circle cx="12" cy="12" r="10" />
                <path d="M12 6v6l4 2" />"#,
        ),
        Glyph::Download => (
            "download",
            r#"<path d="M12 15V3" />
                <path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4" />
                <path d="m7 10 5 5 5-5" />"#,
        ),
        Glyph::FileCode => (
            "file-code",
            r#"<path d="M6 22a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.704.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2z" />
                <path d="M14 2v5a1 1 0 0 0 1 1h5" />
                <path d="M10 12.5 8 15l2 2.5" />
                <path d="m14 12.5 2 2.5-2 2.5" />"#,
        ),
        Glyph::FileImage => (
            "file-image",
            r#"<path d="M6 22a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.704.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2z" />
                <path d="M14 2v5a1 1 0 0 0 1 1h5" />
                <circle cx="10" cy="12" r="2" />
                <path d="m20 17-1.296-1.296a2.41 2.41 0 0 0-3.408 0L9 22" />"#,
        ),
        Glyph::FileText => (
            "file-text",
            r#"<path d="M6 22a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.704.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2z" />
                <path d="M14 2v5a1 1 0 0 0 1 1h5" />
                <path d="M10 9H8" />
                <path d="M16 13H8" />
                <path d="M16 17H8" />"#,
        ),
        Glyph::Folder => (
            "folder",
            r#"<path d="M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z" />"#,
        ),
        Glyph::House => (
            "house",
            r#"<path d="M15 21v-8a1 1 0 0 0-1-1h-4a1 1 0 0 0-1 1v8" />
                <path d="M3 10a2 2 0 0 1 .709-1.528l7-6a2 2 0 0 1 2.582 0l7 6A2 2 0 0 1 21 10v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z" />"#,
        ),
        Glyph::LayoutGrid => (
            "layout-grid",
            r#"<rect width="7" height="7" x="3" y="3" rx="1" />
                <rect width="7" height="7" x="14" y="3" rx="1" />
                <rect width="7" height="7" x="14" y="14" rx="1" />
                <rect width="7" height="7" x="3" y="14" rx="1" />"#,
        ),
        Glyph::List => (
            "list",
            r#"<path d="M3 5h.01" />
                <path d="M3 12h.01" />
                <path d="M3 19h.01" />
                <path d="M8 5h13" />
                <path d="M8 12h13" />
                <path d="M8 19h13" />"#,
        ),
        Glyph::Minus => ("minus", r#"<path d="M5 12h14" />"#),
        Glyph::PanelLeft => (
            "panel-left",
            r#"<rect width="18" height="18" x="3" y="3" rx="2" />
                <path d="M9 3v18" />"#,
        ),
        Glyph::Plus => (
            "plus",
            r#"<path d="M5 12h14" />
                <path d="M12 5v14" />"#,
        ),
        Glyph::RefreshCw => (
            "refresh-cw",
            r#"<path d="M3 12a9 9 0 0 1 9-9 9.75 9.75 0 0 1 6.74 2.74L21 8" />
                <path d="M21 3v5h-5" />
                <path d="M21 12a9 9 0 0 1-9 9 9.75 9.75 0 0 1-6.74-2.74L3 16" />
                <path d="M8 16H3v5" />"#,
        ),
        Glyph::Search => (
            "search",
            r#"<path d="m21 21-4.34-4.34" />
                <circle cx="11" cy="11" r="8" />"#,
        ),
        Glyph::Star => (
            "star",
            r#"<path d="M11.525 2.295a.53.53 0 0 1 .95 0l2.31 4.679a2.12 2.12 0 0 0 1.595 1.16l5.166.756a.53.53 0 0 1 .294.904l-3.736 3.638a2.12 2.12 0 0 0-.611 1.878l.882 5.14a.53.53 0 0 1-.771.56l-4.618-2.428a2.12 2.12 0 0 0-1.973 0L6.396 21.01a.53.53 0 0 1-.77-.56l.881-5.139a2.12 2.12 0 0 0-.611-1.879L2.16 9.795a.53.53 0 0 1 .294-.906l5.165-.755a2.12 2.12 0 0 0 1.597-1.16z" />"#,
        ),
        Glyph::SunMoon => (
            "sun-moon",
            r#"<path d="M12 2v2" />
                <path d="M14.837 16.385a6 6 0 1 1-7.223-7.222c.624-.147.97.66.715 1.248a4 4 0 0 0 5.26 5.259c.589-.255 1.396.09 1.248.715" />
                <path d="M16 12a4 4 0 0 0-4-4" />
                <path d="m19 5-1.256 1.256" />
                <path d="M20 12h2" />"#,
        ),
        Glyph::Trash2 => (
            "trash-2",
            r#"<path d="M10 11v6" />
                <path d="M14 11v6" />
                <path d="M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6" />
                <path d="M3 6h18" />
                <path d="M8 6V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2" />"#,
        ),
        Glyph::Upload => (
            "upload",
            r#"<path d="M12 3v12" />
                <path d="m17 8-5-5-5 5" />
                <path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4" />"#,
        ),
        Glyph::X => (
            "x",
            r#"<path d="M18 6 6 18" />
                <path d="m6 6 12 12" />"#,
        ),
    };
    view! {
        <svg
            class="lucide"
            data-lucide=name
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="2"
            stroke-linecap="round"
            stroke-linejoin="round"
            aria-hidden="true"
            focusable="false"
            inner_html=artwork
        />
    }
}
