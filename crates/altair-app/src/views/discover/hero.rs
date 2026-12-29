use crate::app::AltairApp;
use crate::components::{app_squircle_icon_with_cache, badge_pill};
use crate::state::{AltairState, Screen};
use altair_core::StarterPack;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme as _, Icon, Sizable as _, StyledExt as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

/// Microsoft-Store-style dashboard hero: one large rotating event card on the
/// left (featured Starter Pack, dots underneath), a wide promo card for the
/// next pack at the top-right, and two small promo cards for real catalog
/// apps below it. Sidebar, header and every card share one surface colour
/// and all text stays neutral.
#[allow(clippy::too_many_arguments)]
pub(super) fn render_hero_banner(
    state: &AltairState,
    packs: &[StarterPack],
    active_idx: usize,
    promo_app_indices: &[usize],
    content_width: f32,
    view: Entity<AltairApp>,
    cx: &App,
) -> Div {
    if packs.is_empty() {
        return div();
    }
    let total_packs = packs.len();
    let active_idx = active_idx % total_packs;
    let pack = &packs[active_idx];
    let next_idx = (active_idx + 1) % total_packs;
    let next_pack = &packs[next_idx];
    let wide = content_width >= 980.0;
    let surface = cx.theme().popover;
    let border = cx.theme().border;
    let primary = cx.theme().primary;
    let fg = cx.theme().foreground;
    let muted = cx.theme().muted_foreground;

    // ---- Large event card (left) ----
    let v_prev = view.clone();
    let v_next = view.clone();
    let v_pause = view.clone();
    let v_open = view.clone();
    let v_install = view.clone();
    let app_slugs = pack.app_slugs.clone();
    let paused = state.spotlight_paused;
    let hero_artwork: AnyElement = match pack
        .app_slugs
        .first()
        .and_then(|slug| state.curated_app_by_slug(slug))
    {
        Some(first_app) => v_flex()
            .items_center()
            .justify_center()
            .gap_3()
            .child(app_squircle_icon_with_cache(
                first_app,
                state.icon_paths.get(&first_app.slug).map(|p| p.as_path()),
                if wide { 112.0 } else { 80.0 },
            ))
            .child(
                h_flex()
                    .gap_2()
                    .children(pack.app_slugs.iter().skip(1).take(4).filter_map(|slug| {
                        state.curated_app_by_slug(slug).map(|a| {
                            app_squircle_icon_with_cache(
                                a,
                                state.icon_paths.get(&a.slug).map(|p| p.as_path()),
                                32.0,
                            )
                        })
                    })),
            )
            .into_any_element(),
        None => div().into_any_element(),
    };

    let hero_card = div()
        .id("disc-hero-banner")
        .w_full()
        .h(px(if wide { 348.0 } else { 300.0 }))
        .p_7()
        .rounded(px(16.0))
        .bg(surface)
        .border_1()
        .border_color(border)
        .hover(move |s| s.border_color(primary.opacity(0.45)).shadow_md())
        .child(
            h_flex()
                .h_full()
                .gap_6()
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .h_full()
                        .justify_between()
                        .gap_4()
                        .child(
                            h_flex()
                                .justify_between()
                                .items_center()
                                .flex_wrap()
                                .gap_2()
                                .child(badge_pill(
                                    &state.t("discover-featured-pack-badge"),
                                    fg,
                                    fg.opacity(0.08),
                                ))
                                .when(total_packs > 1, |row| {
                                    row.child(
                                        h_flex()
                                            .gap_1()
                                            .items_center()
                                            .child(
                                                Button::new("hero-toggle-auto")
                                                    .ghost()
                                                    .xsmall()
                                                    .icon(if paused {
                                                        IconName::Play
                                                    } else {
                                                        IconName::Square
                                                    })
                                                    .tooltip(if paused {
                                                        "Resume auto-rotation"
                                                    } else {
                                                        "Pause auto-rotation"
                                                    })
                                                    .on_click(move |_, _, cx| {
                                                        v_pause.update(cx, |app, cx| {
                                                            app.state.spotlight_paused =
                                                                !app.state.spotlight_paused;
                                                            cx.notify();
                                                        });
                                                    }),
                                            )
                                            .child(
                                                Button::new("hero-prev")
                                                    .ghost()
                                                    .xsmall()
                                                    .icon(IconName::ChevronLeft)
                                                    .on_click(move |_, _, cx| {
                                                        v_prev.update(cx, |app, cx| {
                                                            let len = app
                                                                .state
                                                                .starter_packs
                                                                .len()
                                                                .max(1);
                                                            app.state.spotlight_index =
                                                                (app.state.spotlight_index + len
                                                                    - 1)
                                                                    % len;
                                                            app.state
                                                                .spotlight_manual_interaction_at =
                                                                Some(std::time::Instant::now());
                                                            cx.notify();
                                                        });
                                                    }),
                                            )
                                            .child(
                                                Button::new("hero-next")
                                                    .ghost()
                                                    .xsmall()
                                                    .icon(IconName::ChevronRight)
                                                    .on_click(move |_, _, cx| {
                                                        v_next.update(cx, |app, cx| {
                                                            let len = app
                                                                .state
                                                                .starter_packs
                                                                .len()
                                                                .max(1);
                                                            app.state.spotlight_index =
                                                                (app.state.spotlight_index + 1)
                                                                    % len;
                                                            app.state
                                                                .spotlight_manual_interaction_at =
                                                                Some(std::time::Instant::now());
                                                            cx.notify();
                                                        });
                                                    }),
                                            ),
                                    )
                                }),
                        )
                        .child(
                            v_flex()
                                .gap_2()
                                .child(
                                    div()
                                        .text_size(px(34.0))
                                        .line_height(relative(1.15))
                                        .font_bold()
                                        .text_color(fg)
                                        .child(state.localized_pack_name(pack)),
                                )
                                .child(
                                    div()
                                        .text_base()
                                        .line_height(relative(1.35))
                                        .text_color(muted)
                                        .max_w(px(560.0))
                                        .child(state.localized_pack_tagline(pack)),
                                )
                                .child(
                                    div()
                                        .text_sm()
                                        .line_height(relative(1.43))
                                        .text_color(muted)
                                        .max_w(px(560.0))
                                        .h(px(42.0))
                                        .overflow_hidden()
                                        .child(state.localized_pack_description(pack)),
                                ),
                        )
                        .child(
                            h_flex()
                                .gap_2()
                                .flex_wrap()
                                .child(
                                    Button::new("hero-install")
                                        .primary()
                                        .icon(IconName::Download)
                                        .label(state.tf(
                                            "discover-install-all",
                                            &[(
                                                "count",
                                                altair_core::FluentValue::from(
                                                    app_slugs.len() as i64
                                                ),
                                            )],
                                        ))
                                        .on_click(move |_, window, cx| {
                                            let slugs = app_slugs.clone();
                                            v_install.update(cx, |app, cx| {
                                                app.install_pack(&slugs, window, cx);
                                            });
                                        }),
                                )
                                .child(
                                    Button::new("hero-explore")
                                        .outline()
                                        .label(state.t("discover-explore-pack"))
                                        .on_click(move |_, _, cx| {
                                            v_open.update(cx, |app, cx| {
                                                app.navigate(Screen::Packs, cx);
                                            });
                                        }),
                                ),
                        ),
                )
                .child(hero_artwork),
        );

    // Carousel dots under the large card, like the Microsoft Store hero.
    let dots: AnyElement = if total_packs > 1 {
        let v_dots = view.clone();
        h_flex()
            .w_full()
            .justify_center()
            .gap_1p5()
            .children((0..total_packs.min(8)).map(|idx| {
                let is_active = idx == active_idx;
                let v_dot = v_dots.clone();
                div()
                    .id(SharedString::from(format!("hero-dot-{idx}")))
                    .cursor_pointer()
                    .h(px(6.0))
                    .w(px(if is_active { 18.0 } else { 6.0 }))
                    .rounded_full()
                    .bg(if is_active {
                        fg
                    } else {
                        muted.opacity(0.35)
                    })
                    .on_click(move |_, _, cx| {
                        v_dot.update(cx, |app, cx| {
                            app.state.spotlight_index = idx;
                            app.state.spotlight_manual_interaction_at =
                                Some(std::time::Instant::now());
                            cx.notify();
                        });
                    })
            }))
            .into_any_element()
    } else {
        div().into_any_element()
    };

    let hero_column = v_flex()
        .flex_1()
        .min_w_0()
        .gap_2p5()
        .child(hero_card)
        .child(dots);

    // ---- Wide promo card (top-right): the next pack ----
    let v_next_pack = view.clone();
    let next_promo = div()
        .id("disc-hero-next-pack")
        .w_full()
        .flex_1()
        .min_h(px(188.0))
        .p_5()
        .rounded(px(16.0))
        .bg(surface)
        .border_1()
        .border_color(border)
        .cursor_pointer()
        .hover(move |s| s.border_color(primary.opacity(0.45)).shadow_md())
        .tooltip({
            let nm = state.localized_pack_name(next_pack);
            move |window, cx| Tooltip::new(format!("Show {nm}")).build(window, cx)
        })
        .on_click(move |_, _, cx| {
            v_next_pack.update(cx, |app, cx| {
                app.state.spotlight_index = next_idx;
                app.state.spotlight_manual_interaction_at = Some(std::time::Instant::now());
                cx.notify();
            });
        })
        .child(
            v_flex()
                .h_full()
                .justify_between()
                .gap_3()
                .child(
                    v_flex()
                        .gap_1p5()
                        .child(
                            div()
                                .text_lg()
                                .line_height(relative(1.25))
                                .font_semibold()
                                .text_color(fg)
                                .child(state.localized_pack_name(next_pack)),
                        )
                        .child(
                            div()
                                .text_sm()
                                .line_height(relative(1.43))
                                .text_color(muted)
                                .h(px(42.0))
                                .overflow_hidden()
                                .child(state.localized_pack_tagline(next_pack)),
                        ),
                )
                .child(
                    h_flex()
                        .justify_between()
                        .items_center()
                        .gap_2()
                        .child(
                            h_flex().gap_2().children(
                                next_pack.app_slugs.iter().take(5).filter_map(|slug| {
                                    state.curated_app_by_slug(slug).map(|a| {
                                        app_squircle_icon_with_cache(
                                            a,
                                            state.icon_paths.get(&a.slug).map(|p| p.as_path()),
                                            32.0,
                                        )
                                    })
                                }),
                            ),
                        )
                        .child(
                            h_flex()
                                .gap_1()
                                .items_center()
                                .child(
                                    div()
                                        .text_sm()
                                        .font_medium()
                                        .text_color(muted)
                                        .child(state.t("discover-explore-pack")),
                                )
                                .child(Icon::new(IconName::ChevronRight).small()),
                        ),
                ),
        );

    // ---- Two small promo cards (bottom-right): real catalog apps ----
    let promo_cards: Vec<AnyElement> = promo_app_indices
        .iter()
        .take(2)
        .filter_map(|&curated_idx| {
            let app = state.curated_apps.get(curated_idx)?;
            let v_open_app = view.clone();
            let slug = app.slug.clone();
            let category = app
                .categories
                .first()
                .map(|c| state.localized_category_short(c))
                .unwrap_or_else(|| app.publisher.clone());
            Some(
                div()
                    .id(SharedString::from(format!("disc-hero-promo-{}", app.slug)))
                    .flex_1()
                    .min_w_0()
                    .min_h(px(148.0))
                    .p_4()
                    .rounded(px(16.0))
                    .bg(surface)
                    .border_1()
                    .border_color(border)
                    .cursor_pointer()
                    .hover(move |s| s.border_color(primary.opacity(0.45)).shadow_md())
                    .tooltip({
                        let nm = app.name.clone();
                        move |window, cx| {
                            Tooltip::new(format!("Open {nm} details")).build(window, cx)
                        }
                    })
                    .on_click(move |_, _, cx| {
                        let s = slug.clone();
                        v_open_app.update(cx, |app, cx| {
                            app.open_app_detail(&s, cx);
                        });
                    })
                    .child(
                        v_flex()
                            .h_full()
                            .justify_between()
                            .gap_2()
                            .child(app_squircle_icon_with_cache(
                                app,
                                state.icon_paths.get(&app.slug).map(|p| p.as_path()),
                                48.0,
                            ))
                            .child(
                                v_flex()
                                    .gap_0p5()
                                    .child(
                                        div()
                                            .text_base()
                                            .line_height(relative(1.25))
                                            .font_semibold()
                                            .text_color(fg)
                                            .truncate()
                                            .child(app.name.clone()),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .line_height(relative(1.34))
                                            .text_color(muted)
                                            .truncate()
                                            .child(category),
                                    ),
                            ),
                    )
                    .into_any_element(),
            )
        })
        .collect();

    let side_column = v_flex()
        .gap_3()
        .when(wide, |col| {
            col.w(px((content_width * 0.36).clamp(300.0, 520.0)))
                .flex_none()
        })
        .when(!wide, |col| col.w_full())
        .child(next_promo)
        .when(!promo_cards.is_empty(), |col| {
            col.child(h_flex().gap_3().children(promo_cards))
        });

    if wide {
        h_flex()
            .w_full()
            .gap_3()
            .items_start()
            .child(hero_column)
            .child(side_column)
    } else {
        v_flex()
            .w_full()
            .gap_3()
            .child(hero_column)
            .child(side_column)
    }
}
