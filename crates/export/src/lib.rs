use designcraft_canvas::{CanvasProject, Screen, UiNodeKind};

pub fn export_screen_html(project: &CanvasProject, screen: &Screen) -> String {
    let t = &project.tokens;
    let mut body = String::new();
    for node in &screen.nodes {
        match &node.kind {
            UiNodeKind::Header { title } => {
                body.push_str(&format!("  <header><h1>{title}</h1></header>\n"));
            }
            UiNodeKind::Hero { headline, subtitle, cta } => {
                body.push_str(&format!(
                    "  <section><h2>{headline}</h2><p>{subtitle}</p><button>{cta}</button></section>\n"
                ));
            }
            UiNodeKind::Card { title, body: text } => {
                body.push_str(&format!(
                    "  <article><h3>{title}</h3><p>{text}</p></article>\n"
                ));
            }
            UiNodeKind::Button { label } => {
                body.push_str(&format!("  <button>{label}</button>\n"));
            }
        }
    }

    format!(
        "<!doctype html>\n<html>\n<head>\n<meta charset=\"utf-8\">\n<title>{}</title>\n<style>body{{background:{};color:{};font-family:{},sans-serif;}}button{{background:{};color:#fff;border-radius:{}px;padding:8px 16px;border:0;}}</style>\n</head>\n<body>\n{body}</body>\n</html>\n",
        screen.name, t.surface, t.text, t.font_family, t.primary, t.radius_md
    )
}
