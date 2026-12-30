use crate::app::AltairApp;
use crate::components::{
    active_task_pill, app_squircle_icon_with_cache, badge_pill, overflow_menu_button, sticky_page,
};
use crate::state::{AppDetailTab, Screen};
use crate::toasts::ToastLevel;
use altair_core::{BadgeKind, PackageSourceKind};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::menu::PopupMenuItem;
use gpui_kit::component::progress::Progress;
use gpui_kit::component::tab::{Tab, TabBar};
use gpui_kit::component::{ActiveTheme as _, Sizable as _, StyledExt as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

/// Screen 3: Detailed App View with Split Install options, Release Notes, Version Picker, and Gallery.
mod options;
mod tabs;
use options::render_detail_options_panel;
use tabs::render_detail_tab_body;

pub fn render_app_detail(
    app_root: &AltairApp,
    slug: &str,
    view: Entity<AltairApp>,
    cx: &App,
) -> impl IntoElement {
    let state = &app_root.state;
    let Some(app) = state.resolve_catalog_app(slug) else {
        return div()
            .p_8()
            .child("Application not found in catalog.")
            .into_any_element();
    };

    let installed = state.find_installed_for_app(&app);
    let installed_key = installed.map(|i| i.effective_package_id().to_string());
    let skipped_versions = installed_key
        .as_deref()
        .map(|k| state.skipped_versions_for_key(k))
        .unwrap_or_default();
    let active_task = state.active_task_for_app(&app);
    let failed_task_id = state
        .latest_failed_task_for_app(&app)
        .filter(|_| active_task.is_none() && !altair_pm::is_running_elevated())
        .map(|t| t.id);
    let primary_cat = app
        .categories
        .first()
        .map(|s| state.localized_category_name(s))
        .unwrap_or_else(|| "Software".to_string());

    let v_back = view.clone();
    let v_install = view.clone();
    let v_uninstall = view.clone();
    let v_tabs = view.clone();
    let app_slug = app.slug.clone();
    let app_slug4 = app.slug.clone();
    let winget_id = app.sources.winget.clone();
    let (active_source, preferred_pkg_id) = if let Some(inst) = installed {
        (
            Some(inst.source),
            Some(inst.effective_package_id().to_string()),
        )
    } else {
        match state.resolve_install_source_for_app(&app, false) {
            Some((src, id)) => (Some(src), Some(id)),
            None => (None, winget_id.clone()),
        }
    };
    let saved_pkg_opts = preferred_pkg_id
        .as_deref()
        .and_then(|id| state.saved_options_for_app(&app, id));
    let has_custom_pkg_opts = saved_pkg_opts.is_some();
    let sha_info = state
        .release_sha256
        .get(&app.slug)
        .or_else(|| {
            preferred_pkg_id
                .as_deref()
                .and_then(|id| state.release_sha256.get(id))
        })
        .cloned();
    let homepage = app.homepage.clone();
    let github_repo = app.sources.github_repo.clone();
    // Effective GitHub repo: catalog link, else discovered, else parsed from homepage
    // (e.g. Deno: homepage is github.com/denoland/deno but no catalog github_repo).
    let effective_repo = github_repo
        .clone()
        .or_else(|| state.discovered_github_repos.get(&app.slug).cloned())
        .or_else(|| altair_pm::extract_github_owner_repo(&app.homepage));

    // Plain data captured by the overflow (three-dot) menu builder. The builder
    // may be called more than once, so it clones these captures on every call.
    let menu_view = view.clone();
    let menu_app = app.clone();
    let menu_is_fav = state.is_catalog_app_favorited(&app);
    let menu_cli_cmd: Option<String> =
        active_source
            .zip(preferred_pkg_id.clone())
            .and_then(|(src, id)| match src {
                PackageSourceKind::Winget
                    if altair_pm::validate_package_identifier(&id, "package ID").is_ok() =>
                {
                    Some(format!("winget install --id {id} --exact"))
                }
                PackageSourceKind::Scoop if altair_pm::validate_scoop_target(&id).is_ok() => {
                    Some(format!("scoop install {id}"))
                }
                PackageSourceKind::Chocolatey
                    if altair_pm::validate_package_identifier(&id, "package ID").is_ok() =>
                {
                    Some(format!("choco install {id} -y"))
                }
                _ => None,
            });
    let menu_share_url = altair_core::build_smart_share_url(&app);
    let hero_share_url = menu_share_url.clone();
    let v_share = view.clone();
    let menu_installed = installed
        .zip(installed_key.clone())
        .map(|(inst, key)| (key, inst.is_pinned, inst.is_ignored));
    let menu_skipped = skipped_versions.clone();
    let menu_failed_task_id = failed_task_id;
    let menu_has_active_task = active_task.is_some();
    let menu_has_scoop = app.sources.scoop.is_some();
    let menu_show_interactive = installed.is_none()
        && !active_source.is_some_and(|src| src == PackageSourceKind::Scoop || src.is_dev_tool());
    let menu_show_gh_track = installed.is_some_and(|i| {
        !i.is_altair_app()
            && !i.source.is_dev_tool()
            && (i.source == PackageSourceKind::Unknown
                || i.effective_update_source() == PackageSourceKind::GitHub
                || github_repo.is_some()
                || state.custom_or_catalog_github_repo(i).is_some())
    }) && preferred_pkg_id.is_some();
    let menu_pid = preferred_pkg_id.clone();
    let menu_hint = installed
        .and_then(|i| state.suggested_github_hint_for(i))
        .map(str::to_string);
    let menu_repo = github_repo.clone();
    let menu_slug = app.slug.clone();
    let menu_winget = winget_id.clone();
    let menu_homepage = homepage.clone();
    let menu_active_source = active_source;
    let menu_options_open = state.detail_options_open;
    let menu_has_custom_opts = has_custom_pkg_opts;

    // Breadcrumb header: back chevron + Category / AppName.
    // Copy WinGet / Homepage live in the hero overflow menu now.
    let header = h_flex()
        .gap_2()
        .items_center()
        .child(
            Button::new("detail-back")
                .ghost()
                .small()
                .icon(IconName::ChevronLeft)
                .tooltip("Return to previous screen (Esc)")
                .on_click(move |_, _, cx| {
                    v_back.update(cx, |this, cx| this.go_back(cx));
                }),
        )
        .child(
            div()
                .text_sm()
                .text_color(cx.theme().muted_foreground)
                .child(primary_cat.clone()),
        )
        .child(
            div()
                .text_sm()
                .text_color(cx.theme().muted_foreground)
                .child("/"),
        )
        .child(
            div()
                .text_sm()
                .font_semibold()
                .text_color(cx.theme().foreground)
                .child(app.name.clone()),
        );

    // "Discover more" sidebar (Microsoft Store style): related apps from the
    // same category, most popular first.
    let discover_sidebar = {
        let primary_raw = app.categories.first().cloned().unwrap_or_default();
        let mut related: Vec<altair_core::CatalogApp> = state
            .curated_apps
            .iter()
            .filter(|a| a.slug != app.slug && a.categories.contains(&primary_raw))
            .cloned()
            .collect();
        related.sort_by_key(|a| std::cmp::Reverse(a.popularity_score));
        related.truncate(6);
        if related.len() < 3 {
            let mut fill: Vec<altair_core::CatalogApp> = state
                .curated_apps
                .iter()
                .filter(|a| a.slug != app.slug && !related.iter().any(|r| r.slug == a.slug))
                .cloned()
                .collect();
            fill.sort_by_key(|a| std::cmp::Reverse(a.popularity_score));
            related.extend(fill.into_iter().take(6 - related.len()));
        }
        let v_disc = view.clone();
        v_flex()
            .w(px(300.0))
            .flex_none()
            .gap_1()
            .p_4()
            .rounded(px(14.0))
            .bg(cx.theme().popover)
            .border_1()
            .border_color(cx.theme().border)
            .child(
                h_flex()
                    .justify_between()
                    .items_center()
                    .pb_2()
                    .child(
                        div()
                            .text_lg()
                            .font_semibold()
                            .text_color(cx.theme().foreground)
                            .child("Discover more"),
                    )
                    .child(
                        div()
                            .text_lg()
                            .text_color(cx.theme().muted_foreground)
                            .child("\u{203a}"),
                    ),
            )
            .children(related.into_iter().map(|rel| {
                let rel_slug = rel.slug.clone();
                let v = v_disc.clone();
                let rel_cat = rel
                    .categories
                    .first()
                    .map(|c| state.localized_category_name(c))
                    .unwrap_or_else(|| "Software".to_string());
                let rel_installed = state.find_installed_for_app(&rel).is_some();
                let hover_bg = cx.theme().secondary;
                div()
                    .id(SharedString::from(format!("discover-more-{rel_slug}")))
                    .p_2()
                    .rounded(px(10.0))
                    .cursor_pointer()
                    .hover(move |s| s.bg(hover_bg))
                    .on_click(move |_, _, cx| {
                        let slug = rel_slug.clone();
                        v.update(cx, |this, cx| this.open_app_detail(&slug, cx));
                    })
                    .child(
                        h_flex()
                            .gap_3()
                            .items_center()
                            .child(app_squircle_icon_with_cache(
                                &rel,
                                state.icon_paths.get(&rel.slug).map(|p| p.as_path()),
                                48.0,
                            ))
                            .child(
                                v_flex()
                                    .flex_1()
                                    .min_w_0()
                                    .gap_0p5()
                                    .child(
                                        div()
                                            .text_sm()
                                            .font_semibold()
                                            .text_color(cx.theme().foreground)
                                            .truncate()
                                            .child(rel.name.clone()),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(cx.theme().muted_foreground)
                                            .truncate()
                                            .child(rel_cat),
                                    ),
                            )
                            .child(badge_pill(
                                if rel_installed { "Installed" } else { "Free" },
                                cx.theme().muted_foreground,
                                cx.theme().secondary,
                            )),
                    )
            }))
    };

    let body = v_flex()
        .gap_5()
        .w_full()
        // Hero Header Card
        .child(
            div()
                .p_8()
                .rounded(px(14.0))
                .bg(linear_gradient(
                    180.0,
                    linear_color_stop(cx.theme().accent.opacity(0.20), 0.0),
                    linear_color_stop(cx.theme().popover, 1.0),
                ))
                .border_1()
                .border_color(cx.theme().border)
                .child(
                    h_flex()
                        .gap_5()
                        .items_start()
                        .flex_wrap()
                        .child(app_squircle_icon_with_cache(
                            &app,
                            state.icon_paths.get(&app.slug).map(|p| p.as_path()),
                            112.0,
                        ))
                        .child(
                            v_flex()
                                .flex_1()
                                .min_w(px(260.0))
                                .gap_2()
                                .child(
                                    h_flex()
                                        .gap_2()
                                        .items_center()
                                        .child(
                                            div()
                                                .text_size(px(38.0))
                                                .font_bold()
                                                .text_color(cx.theme().foreground)
                                                .child(app.name.clone()),
                                        )
                                        .when(app.has_badge(BadgeKind::Verified), |this| {
                                            this.child(badge_pill(
                                                "Verified",
                                                cx.theme().primary,
                                                cx.theme().primary.opacity(0.16),
                                            ))
                                        })
                                        .when(installed.is_some_and(|i| i.is_pinned), |this| {
                                            this.child(badge_pill(
                                                "Version Pinned",
                                                cx.theme().accent,
                                                cx.theme().accent.opacity(0.16),
                                            ))
                                        })
                                        .when(installed.is_some_and(|i| i.is_ignored), |this| {
                                            this.child(badge_pill(
                                                "Ignored Updates",
                                                cx.theme().warning,
                                                cx.theme().warning.opacity(0.16),
                                            ))
                                        })
                                        .children(skipped_versions.iter().map(|ver| {
                                            badge_pill(
                                                &format!("Skipped v{ver}"),
                                                cx.theme().muted_foreground,
                                                cx.theme().secondary,
                                            )
                                        })),
                                )
                                .when(!app.summary.trim().is_empty(), |this| {
                                    this.child(
                                        div()
                                            .text_base()
                                            .text_color(cx.theme().muted_foreground)
                                            .child(app.summary.clone()),
                                    )
                                })
                                .child(
                                    div()
                                        .text_sm()
                                        .text_color(cx.theme().muted_foreground)
                                        .child(app.publisher.clone()),
                                )
                                .child(
                                    h_flex()
                                        .gap_2()
                                        .items_center()
                                        .when(app.popularity_score > 0, |this| {
                                            this.child(
                                                div()
                                                    .text_sm()
                                                    .font_semibold()
                                                    .text_color(cx.theme().foreground)
                                                    .child(format!(
                                                        "\u{2605} {} popularity",
                                                        app.popularity_score
                                                    )),
                                            )
                                            .child(
                                                div()
                                                    .text_sm()
                                                    .text_color(cx.theme().muted_foreground)
                                                    .child("|"),
                                            )
                                        })
                                        .child(
                                            div()
                                                .text_sm()
                                                .text_color(cx.theme().muted_foreground)
                                                .child(primary_cat.clone()),
                                        )
                                        .when(!app.license.is_empty(), |this| {
                                            this.child(
                                                div()
                                                    .text_sm()
                                                    .text_color(cx.theme().muted_foreground)
                                                    .child(format!("| {}", app.license)),
                                            )
                                        }),
                                )
                                .child(
                                    h_flex()
                                        .gap_2()
                                        .flex_wrap()
                                        .child(badge_pill(
                                            &primary_cat,
                                            cx.theme().foreground,
                                            cx.theme().secondary,
                                        ))
                                        .when(!app.license.is_empty(), |this| {
                                            this.child(badge_pill(
                                                &app.license,
                                                cx.theme().foreground,
                                                cx.theme().secondary,
                                            ))
                                        })
                                        .children({
                                            let inst_ver = installed
                                                .map(|i| {
                                                    altair_core::normalize_display_version(
                                                        &i.installed_version,
                                                    )
                                                })
                                                .filter(|v| !v.is_empty());
                                            let pend_ver = installed
                                                .and_then(|i| i.available_version.as_deref())
                                                .map(altair_core::normalize_display_version)
                                                .filter(|v| !v.is_empty());
                                            let rel_ver = state
                                                .release_notes
                                                .get(&app.slug)
                                                .map(|r| {
                                                    altair_core::normalize_display_version(
                                                        &r.tag_name,
                                                    )
                                                })
                                                .filter(|v| !v.is_empty());
                                            let wg_ver = app
                                                .sources
                                                .winget
                                                .as_deref()
                                                .and_then(|id| state.available_versions.get(id))
                                                .and_then(|vs| vs.first())
                                                .map(|v| altair_core::normalize_display_version(v))
                                                .filter(|v| !v.is_empty());
                                            let cat_ver = {
                                                let cv = altair_core::normalize_display_version(
                                                    &app.version,
                                                );
                                                (!cv.is_empty()).then_some(cv)
                                            };
                                            let mut latest_ver: Option<String> = None;
                                            for cand in [cat_ver, rel_ver, wg_ver]
                                                .into_iter()
                                                .flatten()
                                            {
                                                latest_ver = Some(match latest_ver {
                                                    None => cand,
                                                    Some(cur) => {
                                                        altair_core::prefer_higher_version(
                                                            &cur, &cand,
                                                        )
                                                        .to_string()
                                                    }
                                                });
                                            }
                                            let mut pills: Vec<Div> = Vec::new();
                                            if let Some(iv) = inst_ver.as_ref() {
                                                pills.push(badge_pill(
                                                    &format!("Installed v{iv}"),
                                                    cx.theme().success,
                                                    cx.theme().success.opacity(0.16),
                                                ));
                                            } else if installed.is_some() {
                                                pills.push(badge_pill(
                                                    "Installed",
                                                    cx.theme().success,
                                                    cx.theme().success.opacity(0.16),
                                                ));
                                            }
                                            if let Some(uv) = pend_ver.as_ref() {
                                                pills.push(badge_pill(
                                                    &format!("Update v{uv}"),
                                                    cx.theme().primary,
                                                    cx.theme().primary.opacity(0.16),
                                                ));
                                            } else if let Some(lv) = latest_ver {
                                                let show_latest = match inst_ver.as_deref() {
                                                    Some(iv) => {
                                                        altair_core::compare_versions_clean(iv, &lv)
                                                            == altair_core::VersionComparison::Newer
                                                    }
                                                    None => true,
                                                };
                                                if show_latest {
                                                    pills.push(badge_pill(
                                                        &if installed.is_some() {
                                                            format!("Latest v{lv}")
                                                        } else {
                                                            format!("v{lv}")
                                                        },
                                                        cx.theme().accent,
                                                        cx.theme().accent.opacity(0.15),
                                                    ));
                                                }
                                            }
                                            pills
                                        })
                                        .when_some(app.size_mb, |this, mb| {
                                            this.child(badge_pill(
                                                &format!("{mb:.1} MB"),
                                                cx.theme().muted_foreground,
                                                cx.theme().secondary,
                                            ))
                                        })
                                        .when(app.has_badge(BadgeKind::Foss), |this| {
                                            this.child(badge_pill(
                                                "Open Source",
                                                cx.theme().success,
                                                cx.theme().success.opacity(0.15),
                                            ))
                                        })
                                        .when(has_custom_pkg_opts, |this| {
                                            this.child(badge_pill(
                                                "Custom Options",
                                                cx.theme().primary,
                                                cx.theme().primary.opacity(0.14),
                                            ))
                                        })
                                        .when_some(sha_info.clone(), |this, (digest, src)| {
                                            let short_hex: String = digest.chars().take(12).collect();
                                            let _ = src;
                                            this.child(badge_pill(
                                                &format!("SHA-256: {short_hex}…"),
                                                cx.theme().success,
                                                cx.theme().success.opacity(0.16),
                                            ))
                                        })
                                        .when(
                                            sha_info.is_none() && github_repo.is_some(),
                                            |this| {
                                                this.child(badge_pill(
                                                    "No Checksum Published",
                                                    cx.theme().muted_foreground,
                                                    cx.theme().secondary,
                                                ))
                                            },
                                        )
                                        .when_some(installed, |this, inst| {
                                            let tech = inst.installer_tech();
                                            let needs_adm = inst.likely_requires_admin();
                                            let eff_upd = inst.effective_update_source();
                                            let dual_upd = inst.has_pending_update()
                                                && eff_upd != inst.source;
                                            this.child(badge_pill(
                                                tech.display_label(),
                                                cx.theme().muted_foreground,
                                                cx.theme().secondary,
                                            ))
                                            .when(dual_upd, |row| {
                                                row.child(badge_pill(
                                                    &format!(
                                                        "{} → Update via {}",
                                                        inst.source.display_name(),
                                                        eff_upd.display_name()
                                                    ),
                                                    cx.theme().primary,
                                                    cx.theme().primary.opacity(0.16),
                                                ))
                                            })
                                            .when(
                                                inst.has_pending_update()
                                                    && inst.is_self_updating
                                                    && state.settings.auto_ignore_self_updaters,
                                                |row| {
                                                    row.child(badge_pill(
                                                        "Hidden in Updates (Self-Updating)",
                                                        cx.theme().warning,
                                                        cx.theme().warning.opacity(0.15),
                                                    ))
                                                },
                                            )
                                            .child(badge_pill(
                                                if needs_adm {
                                                    "Admin UAC"
                                                } else {
                                                    "No Admin Required"
                                                },
                                                if needs_adm {
                                                    cx.theme().warning
                                                } else {
                                                    cx.theme().success
                                                },
                                                if needs_adm {
                                                    cx.theme().warning.opacity(0.15)
                                                } else {
                                                    cx.theme().success.opacity(0.15)
                                                },
                                            ))
                                        }),
                                )
                                // Primary actions below the hero info.
                                .child(
                                    h_flex()
                                        .gap_2()
                                        .flex_wrap()
                                        .items_center()
                                        .pt_2()
                                        .child(
if let Some(task) = active_task {
                            let v_q = view.clone();
                            h_flex()
                                .gap_2()
                                .items_center()
                                .child(active_task_pill(task, cx))
                                .child(
                                    Button::new("detail-view-q")
                                        .outline()
                                        .small()
                                        .label("View Queue")
                                        .on_click(move |_, _, cx| {
                                            v_q.update(cx, |this, cx| {
                                                this.navigate(Screen::Queue, cx)
                                            });
                                        }),
                                )
                                .into_any_element()
                        } else if let Some(inst) = installed {
                            let has_upd = inst.has_pending_update();
                            let id_for_uninst = inst.effective_package_id().to_string();
                            let name_for_uninst = inst.name.clone();
                            let name_for_launch = inst.name.clone();
                            let loc_for_launch = inst.install_location.clone();
                            let src_for_uninst = inst.source;
                            let v_launch = v_uninstall.clone();
                            h_flex()
                                .gap_2()
                                .when(has_upd, |this| {
                                    let s = app_slug.clone();
                                    let v = v_install.clone();
                                    let avail_clean = inst
                                        .available_version
                                        .as_deref()
                                        .map(altair_core::normalize_display_version)
                                        .filter(|ver| !ver.is_empty());
                                    let upd_label = avail_clean
                                        .map(|ver| format!("Update (v{ver})"))
                                        .unwrap_or_else(|| "Update".to_string());
                                    this.child(
                                        Button::new("detail-update")
                                            .outline()
                                            .icon(IconName::ArrowUp)
                                            .label(upd_label)
                                            .on_click(move |_, window, cx| {
                                                let slug = s.clone();
                                                v.update(cx, |this, cx| {
                                                    this.enqueue_upgrade_by_slug(
                                                        &slug, window, cx,
                                                    )
                                                });
                                            }),
                                    )
                                })
                                .child(
                                    Button::new("detail-launch")
                                        .primary()
                                        .icon(IconName::ExternalLink)
                                        .label("Open")
                                        .tooltip("Launch installed application")
                                        .on_click(move |_, window, cx| {
                                            let loc = loc_for_launch.clone();
                                            let nm = name_for_launch.clone();
                                            v_launch.update(cx, |this, cx| {
                                                this.launch_app_from_library(
                                                    loc, nm, window, cx,
                                                )
                                            });
                                        }),
                                )
                                .child(
                                    Button::new("detail-uninstall")
                                        .danger()
                                        .outline()
                                        .icon(IconName::Trash)
                                        .label("Uninstall")
                                        .tooltip("Uninstall package and optionally scan leftovers")
                                        .on_click(move |_, window, cx| {
                                            let id = id_for_uninst.clone();
                                            let nm = name_for_uninst.clone();
                                            v_uninstall.update(cx, |this, cx| {
                                                this.enqueue_uninstall(
                                                    &nm,
                                                    &id,
                                                    src_for_uninst,
                                                    window,
                                                    cx,
                                                );
                                            });
                                        }),
                                )
                                .into_any_element()
                        } else {
                            Button::new("detail-install")
                                .primary()
                                .icon(IconName::Download)
                                .label(
                                    state
                                        .selected_install_version
                                        .as_deref()
                                        .map(|v| format!("Install v{v}"))
                                        .unwrap_or_else(|| "Install Silent".to_string()),
                                )
                                .tooltip("Queue silent unattended installation")
                                .on_click(move |_, window, cx| {
                                    let slug = app_slug.clone();
                                    v_install.update(cx, |this, cx| {
                                        this.enqueue_install_from_detail(
                                            &slug, false, false, window, cx,
                                        )
                                    });
                                })
                                .into_any_element()
                                        }
                                        )
                                        .when(!homepage.is_empty(), |this| {
                                            let url = homepage.clone();
                                            this.child(
                                                Button::new("detail-go-website")
                                                    .outline()
                                                    .icon(IconName::Globe)
                                                    .label("Go to website")
                                                    .tooltip("Open official publisher website in browser")
                                                    .on_click(move |_, _, cx| {
                                                        if let Some(safe) =
                                                            crate::media::validate_external_open_url(&url)
                                                        {
                                                            cx.open_url(&safe);
                                                        }
                                                    }),
                                            )
                                        })
                                        .when_some(effective_repo.clone(), |this, repo| {
                                            let url = format!("https://github.com/{repo}");
                                            this.child(
                                                Button::new("detail-star-github")
                                                    .outline()
                                                    .icon(IconName::Star)
                                                    .label("Star on GitHub")
                                                    .tooltip(format!("Open {repo} on GitHub"))
                                                    .on_click(move |_, _, cx| {
                                                        if let Some(safe) =
                                                            crate::media::validate_external_open_url(&url)
                                                        {
                                                            cx.open_url(&safe);
                                                        }
                                                    }),
                                            )
                                        })
                                        .when_some(hero_share_url, |this, share_url| {
                                            let v = v_share.clone();
                                            this.child(
                                                Button::new("detail-share")
                                                    .ghost()
                                                    .icon(IconName::Link2)
                                                    .tooltip("Share")
                                                    .on_click(move |_, _, cx| {
                                                        cx.write_to_clipboard(
                                                            ClipboardItem::new_string(
                                                                share_url.clone(),
                                                            ),
                                                        );
                                                        v.update(cx, |app, cx| {
                                                            app.push_toast(
                                                                None,
                                                                "Share link copied".to_string(),
                                                                Some(ToastLevel::Success),
                                                                cx,
                                                            );
                                                        });
                                                    }),
                                            )
                                        })
                                        .when_some(active_task, |this, task| {
                                            this.child(
                                                v_flex().w(px(230.0)).gap_1().child(
                                                    Progress::new("detail-prog")
                                                        .loading(task.progress <= 0.5)
                                                        .value(task.progress),
                                                ),
                                            )
                                        }),
                                )
                        )
                        // Secondary actions: three-dot overflow menu, top-right of hero.
                        .child(overflow_menu_button(
                            "detail-more-actions",
                            "More actions",
                            move |menu, _, _| {
                                // Clone captures: builder may be called multiple times.
                                let view = menu_view.clone();
                                let app = menu_app.clone();
                                let cli_cmd = menu_cli_cmd.clone();
                                let share_url = menu_share_url.clone();
                                let installed_info = menu_installed.clone();
                                let skipped = menu_skipped.clone();
                                let pid = menu_pid.clone();
                                let hint = menu_hint.clone();
                                let repo = menu_repo.clone();
                                let slug = menu_slug.clone();
                                let winget = menu_winget.clone();
                                let homepage = menu_homepage.clone();
                                let is_fav = menu_is_fav;
                                let failed_task_id = menu_failed_task_id;
                                let has_active_task = menu_has_active_task;
                                let has_scoop = menu_has_scoop;
                                let show_interactive = menu_show_interactive;
                                let show_gh_track = menu_show_gh_track;
                                let active_source = menu_active_source;
                                let options_open = menu_options_open;
                                let has_custom_opts = menu_has_custom_opts;

                                let mut menu = menu.min_w(px(250.0));

                                {
                                    let v = view.clone();
                                    let a = app.clone();
                                    menu = menu.item(
                                        PopupMenuItem::new(if is_fav {
                                            "Remove from Favorites"
                                        } else {
                                            "Favorite"
                                        })
                                        .icon(IconName::Star)
                                        .on_click(move |_, _, cx| {
                                            let a = a.clone();
                                            v.update(cx, |this, cx| {
                                                this.toggle_favorite_catalog(&a, cx);
                                            });
                                        }),
                                    );
                                }
                                if let Some(cmd_str) = cli_cmd {
                                    let v = view.clone();
                                    menu = menu.item(
                                        PopupMenuItem::new("Copy CLI")
                                            .icon(IconName::Terminal)
                                            .on_click(move |_, _, cx| {
                                                cx.write_to_clipboard(ClipboardItem::new_string(
                                                    cmd_str.clone(),
                                                ));
                                                let shown = cmd_str.clone();
                                                v.update(cx, |app, cx| {
                                                    app.push_toast(
                                                        None,
                                                        format!("Copied: {shown}"),
                                                        Some(ToastLevel::Success),
                                                        cx,
                                                    );
                                                });
                                            }),
                                    );
                                }
                                if let Some(share_url) = share_url {
                                    let v = view.clone();
                                    let app_nm = app.name.clone();
                                    menu = menu.item(
                                        PopupMenuItem::new("Share Link")
                                            .icon(IconName::Link2)
                                            .on_click(move |_, _, cx| {
                                                cx.write_to_clipboard(ClipboardItem::new_string(
                                                    share_url.clone(),
                                                ));
                                                let nm = app_nm.clone();
                                                v.update(cx, |app, cx| {
                                                    let msg = app.state.tf(
                                                        "share-copied-toast",
                                                        &[(
                                                            "app",
                                                            altair_core::FluentValue::from(nm),
                                                        )],
                                                    );
                                                    app.push_toast(
                                                        None,
                                                        msg,
                                                        Some(ToastLevel::Success),
                                                        cx,
                                                    );
                                                });
                                            }),
                                    );
                                }
                                if let Some((pkg_key, is_pinned, is_ignored)) = installed_info {
                                    let v_pin = view.clone();
                                    let key_pin = pkg_key.clone();
                                    menu = menu.item(
                                        PopupMenuItem::new(if is_pinned {
                                            "Unpin Version"
                                        } else {
                                            "Pin Version"
                                        })
                                        .icon(IconName::Bookmark)
                                        .on_click(move |_, _, cx| {
                                            let k = key_pin.clone();
                                            v_pin.update(cx, |this, cx| this.toggle_pin(&k, cx));
                                        }),
                                    );
                                    let v_ign = view.clone();
                                    let key_ign = pkg_key.clone();
                                    menu = menu.item(
                                        PopupMenuItem::new(if is_ignored {
                                            "Unignore Updates"
                                        } else {
                                            "Ignore Updates"
                                        })
                                        .icon(if is_ignored {
                                            IconName::RotateCcw
                                        } else {
                                            IconName::EyeOff
                                        })
                                        .on_click(move |_, _, cx| {
                                            let k = key_ign.clone();
                                            v_ign.update(cx, |this, cx| {
                                                this.toggle_ignore_package(&k, cx)
                                            });
                                        }),
                                    );
                                    for ver in skipped {
                                        let v_unskip = view.clone();
                                        let pk = pkg_key.clone();
                                        menu = menu.item(
                                            PopupMenuItem::new(format!("Clear Skip v{ver}"))
                                                .icon(IconName::RotateCcw)
                                                .on_click(move |_, _, cx| {
                                                    let p = pk.clone();
                                                    let v = ver.clone();
                                                    v_unskip.update(cx, |this, cx| {
                                                        this.unskip_version(&p, &v, cx);
                                                    });
                                                }),
                                        );
                                    }
                                }
                                if !has_active_task {
                                    if let Some(ftid) = failed_task_id {
                                        let v = view.clone();
                                        menu = menu.item(
                                            PopupMenuItem::new("Retry Last Failed as Admin")
                                                .icon(IconName::ShieldCheck)
                                                .on_click(move |_, window, cx| {
                                                    v.update(cx, |app, cx| {
                                                        app.retry_task_as_admin(ftid, window, cx);
                                                    });
                                                }),
                                        );
                                    }
                                    if has_scoop {
                                        let v = view.clone();
                                        let slug = slug.clone();
                                        menu = menu.item(
                                            PopupMenuItem::new("Install Portable (Scoop)")
                                                .icon(IconName::Box)
                                                .on_click(move |_, window, cx| {
                                                    let slug = slug.clone();
                                                    v.update(cx, |this, cx| {
                                                        this.enqueue_install_from_detail(
                                                            &slug, true, false, window, cx,
                                                        )
                                                    });
                                                }),
                                        );
                                    }
                                    if show_interactive {
                                        let v = view.clone();
                                        let slug = slug.clone();
                                        menu = menu.item(
                                            PopupMenuItem::new("Interactive Wizard")
                                                .icon(IconName::Terminal)
                                                .on_click(move |_, window, cx| {
                                                    let slug = slug.clone();
                                                    v.update(cx, |this, cx| {
                                                        this.enqueue_install_from_detail(
                                                            &slug, false, true, window, cx,
                                                        )
                                                    });
                                                }),
                                        );
                                    }
                                }
                                if show_gh_track {
                                    let v = view.clone();
                                    let pid_gh = pid.clone().unwrap_or_default();
                                    let hint_gh = hint.clone();
                                    let slug_gh = slug.clone();
                                    let repo_gh = repo.clone();
                                    menu = menu.item(
                                        PopupMenuItem::new(if repo_gh.is_some() {
                                            "GitHub Repo"
                                        } else {
                                            "Track GitHub"
                                        })
                                        .icon(IconName::Github)
                                        .on_click(move |_, window, cx| {
                                            let p = pid_gh.clone();
                                            let h = hint_gh.clone();
                                            let s = slug_gh.clone();
                                            let r = repo_gh.clone();
                                            v.update(cx, |this, cx| {
                                                this.state.detail_tab = AppDetailTab::Sources;
                                                this.sync_detail_github_input(
                                                    &p,
                                                    r.as_deref().or(h.as_deref()),
                                                    window,
                                                    cx,
                                                );
                                                if let Some(repo) = r.as_deref() {
                                                    this.fetch_release_notes_if_needed(&s, repo, cx);
                                                }
                                            });
                                        }),
                                    );
                                }
                                if let Some(pid_opts) = pid.clone() {
                                    let v = view.clone();
                                    let slug_opts = slug.clone();
                                    menu = menu.item(
                                        PopupMenuItem::new(if options_open {
                                            "Hide Options"
                                        } else if has_custom_opts {
                                            "Custom Options"
                                        } else {
                                            "Install Options"
                                        })
                                        .icon(IconName::Settings)
                                        .on_click(move |_, window, cx| {
                                            let pid_inner = pid_opts.clone();
                                            let slug_inner = slug_opts.clone();
                                            v.update(cx, |this, cx| {
                                                this.state.detail_options_open =
                                                    !this.state.detail_options_open;
                                                if this.state.detail_options_open {
                                                    this.sync_detail_option_inputs(
                                                        &pid_inner, window, cx,
                                                    );
                                                    if active_source
                                                        == Some(PackageSourceKind::GitHub)
                                                    {
                                                        this.fetch_github_versions(&pid_inner, cx);
                                                        this.fetch_release_notes_if_needed(
                                                            &slug_inner,
                                                            &pid_inner,
                                                            cx,
                                                        );
                                                    }
                                                } else {
                                                    cx.notify();
                                                }
                                            });
                                        }),
                                    );
                                }
                                if winget.is_some() || !homepage.is_empty() {
                                    menu = menu.separator();
                                }
                                if let Some(wg) = winget {
                                    let v = view.clone();
                                    menu = menu.item(
                                        PopupMenuItem::new(format!("Copy {wg}"))
                                            .icon(IconName::Copy)
                                            .on_click(move |_, _, cx| {
                                                cx.write_to_clipboard(ClipboardItem::new_string(
                                                    wg.clone(),
                                                ));
                                                let wg_copy = wg.clone();
                                                v.update(cx, |app, cx| {
                                                    app.push_toast(
                                                        None,
                                                        format!("Copied {wg_copy} to clipboard"),
                                                        Some(ToastLevel::Success),
                                                        cx,
                                                    );
                                                });
                                            }),
                                    );
                                }
                                if !homepage.is_empty() {
                                    menu = menu.item(
                                        PopupMenuItem::new("Homepage")
                                            .icon(IconName::ExternalLink)
                                            .on_click(move |_, _, cx| {
                                                if let Some(safe) =
                                                    crate::media::validate_external_open_url(&homepage)
                                                {
                                                    cx.open_url(&safe);
                                                }
                                            }),
                                    );
                                }
                                menu
                            },
                        ))
                ),
        )
        .child(
            h_flex()
                .gap_5()
                .items_start()
                .flex_wrap()
                .child(
                    v_flex()
                        .flex_1()
                        .min_w(px(420.0))
                        .gap_5()
        .when(state.detail_options_open, |this| {
            if let (Some(src), Some(pid)) = (active_source, preferred_pkg_id.as_deref()) {
                this.child(render_detail_options_panel(
                    app_root,
                    &app,
                    src,
                    pid,
                    saved_pkg_opts.as_ref(),
                    installed.is_some(),
                    view.clone(),
                    cx,
                ))
            } else {
                this
            }
        })
        .child(
            TabBar::new("detail-tabs")
                .selected_index(match state.detail_tab {
                    AppDetailTab::Overview => 0,
                    AppDetailTab::WhatsNew => 1,
                    AppDetailTab::Sources => 2,
                    AppDetailTab::Specs => 3,
                })
                .on_click(move |idx, window, cx| {
                    let slug = app_slug4.clone();
                    let repo = effective_repo.clone();
                    v_tabs.update(cx, |this, cx| {
                        this.state.detail_tab = match *idx {
                            0 => AppDetailTab::Overview,
                            1 => {
                                if let Some(r) = &repo {
                                    this.fetch_release_notes_if_needed(&slug, r, cx);
                                    this.fetch_github_versions(r, cx);
                                }
                                AppDetailTab::WhatsNew
                            }
                            2 => {
                                if let Some(pid) = &preferred_pkg_id {
                                    let r = github_repo.as_deref();
                                    this.sync_detail_github_input(pid, r, window, cx);
                                }
                                AppDetailTab::Sources
                            }
                            _ => AppDetailTab::Specs,
                        };
                        cx.notify();
                    });
                })
                .child(Tab::new().label("Overview"))
                .child(Tab::new().label("What's New"))
                .child(Tab::new().label("Package Sources"))
                .child(Tab::new().label("Technical Specs")),
        )
        .child(render_detail_tab_body(app_root, &app, view, cx)),
                )
                .child(discover_sidebar),
        );

    sticky_page(
        "scroll-detail",
        state.effective_reduced_motion(),
        header,
        body,
        cx,
    )
    .into_any_element()
}
