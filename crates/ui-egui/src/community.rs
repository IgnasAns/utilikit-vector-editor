//! Project links: the website, more free tools and the upstream open-source project, which About and
//! Home list. UtiliKit build: no Discord or ArtCraft links.

use crate::VectorcraftApp;

/// The website, more-tools and open-source links as (English label, URL), in that order: the one
/// source About and Home list them from.
pub fn link_urls(app: &mut VectorcraftApp) -> [(&'static str, String); 3] {
    let l = app.session.execute("help.links", &serde_json::json!({})).unwrap_or_default();
    let url = |k: &str| l[k].as_str().unwrap_or("").to_string();
    [
        (tl!("Website"), url("website")),
        (tl!("More free tools"), url("moreTools")),
        (tl!("Open-source project (VectorCraft)"), url("github")),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The URLs the frame after `app`'s last action asked to open.
    fn opened_in_frame(app: &mut VectorcraftApp, ctx: &egui::Context) -> Vec<String> {
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| app.tick(ui.ctx()));
        out.textures_delta.clear();
        out.platform_output
            .commands
            .into_iter()
            .filter_map(|c| match c {
                egui::OutputCommand::OpenUrl(open) => Some(open.url),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn link_clicks_open_the_right_urls() {
        let mut app = VectorcraftApp::new(vectorcraft_engine::Session::new(), Default::default());
        let ctx = crate::testing::ui_context();
        let mut opened = vec![];
        for id in ["help.website", "help.moreTools", "help.github", "help.reportIssue"] {
            crate::menus::invoke(&mut app, id, serde_json::json!({}));
            opened.extend(opened_in_frame(&mut app, &ctx));
        }
        assert_eq!(
            opened,
            [
                "https://utilikit.eu/vector-editor/",
                "https://utilikit.eu/",
                "https://github.com/storytold/vectorcraft",
                "https://utilikit.eu/vector-editor/#feedback"
            ]
        );
        // The control channel / MCP path returns the URL without opening a browser.
        let v = app.run("help.website", serde_json::json!({})).unwrap();
        assert_eq!(v["url"], "https://utilikit.eu/vector-editor/");
        assert!(opened_in_frame(&mut app, &ctx).is_empty(), "nothing more is opened");
    }

    #[test]
    fn link_urls_reads_the_three_help_links() {
        crate::i18n::set_current(crate::i18n::Lang::EN);
        let mut app = VectorcraftApp::new(vectorcraft_engine::Session::new(), Default::default());
        let links = link_urls(&mut app);
        assert_eq!(links.each_ref().map(|(label, _)| *label), ["Website", "More free tools", "Open-source project (VectorCraft)"]);
        for (label, url) in &links {
            assert!(url.starts_with("https://"), "{label}: {url}");
        }
        assert_eq!(links, link_urls(&mut app), "the order is stable");
    }
}
