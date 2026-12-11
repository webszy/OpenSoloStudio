use std::sync::atomic::{AtomicU64, Ordering};

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::label::Label;
use gpui_kit::component::menu::{DropdownMenu as _, PopupMenuItem};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::select::{Select, SelectEvent, SelectState};
use gpui_kit::component::separator::Separator;
use gpui_kit::component::switch::Switch;
use gpui_kit::component::{
    Disableable as _, Icon, IconName, IndexPath, WindowExt as _, h_flex, v_flex,
};
use gpui_kit::prelude::*;
use gpui_kit::{Entity, Focusable as _, Subscription, Window, px};

use crate::theme::ShellMetrics;

const SELECT_ITEMS: [&str; 3] = ["Native", "Web", "Hybrid"];

pub struct NativeDemo {
    instance: u64,
    name: Entity<InputState>,
    disabled_name: Entity<InputState>,
    checked: bool,
    switched: bool,
    selection: &'static str,
    select: Entity<SelectState<Vec<&'static str>>>,
    clicks: u32,
    menu_action: &'static str,
    dialog_opens: u32,
    _select: Subscription,
}

impl NativeDemo {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        let name = cx.new(|cx| InputState::new(window, cx).placeholder("在这里输入中文"));
        let disabled_name = cx.new(|cx| InputState::new(window, cx).placeholder("Disabled field"));
        // Kit 0.13 stores Input::tab_index but the single-line renderer never
        // applies it. The engine focus handle does, and it can leave the tab order.
        name.update(cx, |state, cx| {
            state.focus_handle(cx).tab_index(6);
        });
        disabled_name.update(cx, |state, cx| {
            state.focus_handle(cx).tab_stop(false);
        });
        let select = cx
            .new(|cx| SelectState::new(SELECT_ITEMS.to_vec(), Some(IndexPath::new(0)), window, cx));
        let _select = cx.subscribe_in(&select, window, |this, _, event, _, cx| {
            if let SelectEvent::Confirm(Some(value)) = event {
                this.selection = value;
                cx.notify();
            }
        });
        Self {
            instance: NEXT.fetch_add(1, Ordering::Relaxed),
            name,
            disabled_name,
            checked: false,
            switched: false,
            selection: SELECT_ITEMS[0],
            select,
            clicks: 0,
            menu_action: "none",
            dialog_opens: 0,
            _select,
        }
    }
}

impl Render for NativeDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let metrics = ShellMetrics::current(cx);
        let instance = self.instance;
        let clicks = self.clicks;
        let checked = self.checked;
        let switched = self.switched;
        let selection = self.selection;
        let menu_action = self.menu_action;
        let dialog_opens = self.dialog_opens;
        let demo = cx.entity().downgrade();

        v_flex()
            .id("native-demo")
            .size_full()
            .gap(metrics.gap)
            .p(metrics.padding)
            .overflow_scrollbar()
            .child(Label::new("Native Demo"))
            .child(
                Label::new(format!(
                    "Instance {instance}. Clicks {clicks}. Checked {checked}. Switch {switched}. Select {selection}. Menu {menu_action}. Dialogs {dialog_opens}."
                ))
                .text_color(metrics.muted_foreground),
            )
            .child(
                Label::new("Leave this page and return. The instance number and field text stay.")
                    .text_color(metrics.muted_foreground),
            )
            .child(group(metrics, "Typography", typography(metrics)))
            .child(group(
                metrics,
                "Button",
                h_flex().flex_wrap().gap(metrics.gap).child(
                    Button::new("primary")
                        .primary()
                        .label("Primary")
                        .tab_index(1)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.clicks = this.clicks.saturating_add(1);
                            cx.notify();
                        })),
                )
                .child(Button::new("secondary").secondary().label("Secondary").tab_index(2))
                .child(Button::new("danger").danger().label("Danger").tab_index(3))
                .child(Button::new("ghost").ghost().label("Ghost").tab_index(4))
                .child(
                    Button::new("disabled-button")
                        .label("Disabled")
                        .disabled(true)
                        .tab_stop(false),
                )
                .child(
                    Button::new("icon-button")
                        .ghost()
                        .icon(Icon::new(IconName::Search))
                        .tooltip("Search tooltip")
                        .accessibility_label("Search")
                        .tab_index(5),
                ),
            ))
            .child(group(
                metrics,
                "Icon",
                h_flex()
                    .gap(metrics.gap)
                    .items_center()
                    .child(Icon::new(IconName::Sun).size_4())
                    .child(Icon::new(IconName::Moon).size_4())
                    .child(Icon::new(IconName::Palette).size_4())
                    .child(Label::new("Sun, Moon, Palette")),
            ))
            .child(group(
                metrics,
                "Text input",
                v_flex()
                    .gap(metrics.gap)
                    .w_full()
                    .child(Input::new(&self.name))
                    .child(Input::new(&self.disabled_name).disabled(true)),
            ))
            .child(group(
                metrics,
                "Checkbox and switch",
                v_flex()
                    .gap(metrics.gap)
                    .child(
                        Checkbox::new("sample-check")
                            .label("Sample option")
                            .checked(checked)
                            .tab_index(7)
                            .on_change(cx.listener(|this, checked: &bool, _, cx| {
                                this.checked = *checked;
                                cx.notify();
                            })),
                    )
                    .child(
                        Checkbox::new("disabled-check")
                            .label("Disabled checkbox")
                            .checked(true)
                            .disabled(true)
                            .tab_stop(false),
                    )
                    .child(
                        Switch::new("sample-switch")
                            .label("Sample switch")
                            .checked(switched)
                            .tab_index(8)
                            .on_change(cx.listener(|this, checked: &bool, _, cx| {
                                this.switched = *checked;
                                cx.notify();
                            })),
                    )
                    .child(
                        Switch::new("disabled-switch")
                            .label("Disabled switch")
                            .checked(true)
                            .disabled(true)
                            .tab_stop(false),
                    ),
            ))
            .child(group(
                metrics,
                "Select",
                Select::new(&self.select)
                    .placeholder("Choose a surface")
                    .accessibility_label("Surface"),
            ))
            .child(group(
                metrics,
                "Tooltip and menu",
                h_flex().gap(metrics.gap).child(
                    Button::new("tooltip-button")
                        .label("Hover for tooltip")
                        .tooltip("Tooltip stays with the pointer")
                        .tab_index(9),
                )
                .child(
                    Button::new("demo-menu")
                        .label("Menu")
                        .tab_index(10)
                        .dropdown_menu(move |menu, _, _| {
                            let mark = demo.clone();
                            let clear = demo.clone();
                            menu.item(
                                PopupMenuItem::new("Mark checked").on_click(move |_, _, cx| {
                                    mark.update(cx, |this, cx| {
                                        this.menu_action = "mark";
                                        this.checked = true;
                                        cx.notify();
                                    })
                                    .ok();
                                }),
                            )
                            .separator()
                            .item(PopupMenuItem::new("Disabled item").disabled(true))
                            .item(PopupMenuItem::new("Clear menu action").on_click(
                                move |_, _, cx| {
                                    clear
                                        .update(cx, |this, cx| {
                                            this.menu_action = "clear";
                                            cx.notify();
                                        })
                                        .ok();
                                },
                            ))
                        }),
                ),
            ))
            .child(group(
                metrics,
                "Dialog",
                Button::new("open-dialog")
                    .label("Open dialog")
                    .tab_index(11)
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.dialog_opens = this.dialog_opens.saturating_add(1);
                        let opens = this.dialog_opens;
                        window.open_dialog(cx, move |dialog, _, _| {
                            dialog
                                .title("Native Demo")
                                .child(Label::new(format!("This dialog has opened {opens} times.")))
                        });
                        cx.notify();
                    })),
            ))
            .child(group(metrics, "Separator", Separator::horizontal()))
            .child(group(
                metrics,
                "Scroll area",
                v_flex()
                    .id("native-scroll")
                    .h(px(160.))
                    .w_full()
                    .overflow_hidden()
                    .rounded(metrics.radius)
                    .border_1()
                    .border_color(metrics.border)
                    .overflow_scrollbar()
                    .p(metrics.gap)
                    .gap(metrics.gap)
                    .children((1usize..=40).map(|row| {
                        Label::new(format!("Scroll row {row}")).id(("native-scroll-row", row))
                    })),
            ))
    }
}

fn typography(metrics: ShellMetrics) -> impl IntoElement {
    v_flex()
        .gap(metrics.gap)
        .child(Label::new("Title").text_xl())
        .child(Label::new("Section").text_lg())
        .child(Label::new("Body text uses the Kit font."))
        .child(
            Label::new("Secondary")
                .text_sm()
                .text_color(metrics.muted_foreground),
        )
}

fn group(metrics: ShellMetrics, title: &'static str, body: impl IntoElement) -> impl IntoElement {
    v_flex()
        .id(title)
        .w_full()
        .gap(metrics.gap)
        .p(metrics.padding)
        .rounded(metrics.radius)
        .border_1()
        .border_color(metrics.border)
        .child(Label::new(title))
        .child(body)
}
