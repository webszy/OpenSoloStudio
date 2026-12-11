use gpui_kit::component::sidebar::{Sidebar, SidebarMenu, SidebarMenuItem};
use gpui_kit::component::{Icon, IconName, h_flex, label::Label};
use gpui_kit::prelude::*;
use gpui_kit::px;

use crate::navigation::Page;

use super::PageSelect;

pub const WIDTH: f32 = 232.;

pub fn page_icon(page: Page) -> IconName {
    match page {
        Page::NativeDemo => IconName::SquareTerminal,
        Page::WebDemo => IconName::Globe,
        Page::HybridDemo => IconName::Frame,
        Page::Settings => IconName::Settings,
    }
}

pub fn sidebar(collapsed: bool, selected: Page, on_select: PageSelect) -> impl IntoElement {
    let items = Page::ALL.map(|page| {
        let on_select = on_select.clone();
        SidebarMenuItem::new(page.title())
            .id(page.id())
            .icon(Icon::new(page_icon(page)))
            .active(page == selected)
            .on_click(move |_, window, cx| on_select(page, window, cx))
    });

    Sidebar::new("app-sidebar")
        .w(px(WIDTH))
        .collapsed(collapsed)
        .header(
            h_flex()
                .items_center()
                .gap_2()
                .overflow_hidden()
                .child(Icon::new(IconName::SquareTerminal).size_4())
                .when(!collapsed, |this| this.child(Label::new("OpenSoloStudio"))),
        )
        .child(SidebarMenu::new().children(items))
}
