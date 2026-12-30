mod account;
mod calendar;
mod calls;
mod chat;
mod preview;
mod theme;
mod top_bar;
mod workspace;

use std::borrow::Cow;

use gpui_kit::component::{Theme, ThemeMode};
use gpui_kit::*;
use workspace::Workspace;

assets::icon_assets!(
    WorkspaceIcons,
    [MessagesSquare, CalendarDays, Phone, Cloud, Ellipsis]
);

struct AppAssets;

impl AssetSource for AppAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if let Some(icon) = WorkspaceIcons.load(path)? {
            return Ok(Some(icon));
        }
        assets::Assets.load(path)
    }

    fn list(&self, prefix: &str) -> Result<Vec<SharedString>> {
        let mut paths = assets::Assets.list(prefix)?;
        paths.extend(WorkspaceIcons.list(prefix)?);
        paths.sort();
        paths.dedup();
        Ok(paths)
    }
}

fn main() {
    application().with_assets(AppAssets).run(|cx| {
        init(cx);
        Theme::change(ThemeMode::Dark, None, cx);
        let options = WindowOptions {
            titlebar: Some(TitlebarOptions {
                title: Some("Kimoi".into()),
                ..Default::default()
            }),
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                None,
                size(px(1080.), px(700.)),
                cx,
            ))),
            window_min_size: Some(size(px(760.), px(520.))),
            ..Default::default()
        };

        let window = cx.open_window(options, |window, cx| {
            let workspace = cx.new(|cx| Workspace::new(window, cx));
            cx.new(|cx| base::Root::new(workspace, window, cx))
        });
        cx.spawn(async move |cx| match window.await {
            Ok(_) => cx.update(|cx| cx.activate(true)),
            Err(error) => {
                eprintln!("Could not open Kimoi: {error:#}");
                cx.update(|cx| cx.quit());
            }
        })
        .detach();
    });
}
