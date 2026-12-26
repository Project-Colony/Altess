//! The family page of the settings. A child module of `builtin::settings_account`.
//! Steam opens a web page for everything but the list of members. Aurora can
//! do most of it here, with buttons that Steam does not have.

use super::*;
use crate::steam::glyphs;
use egui::{Align, Layout, UiBuilder, pos2};
use model::{Family, Persona};
use ui::steam_style::{self as s, Look};

const MANAGE: &str = "https://store.steampowered.com/account/familymanagement";
/// Space between the cards of two members.
const APART: f32 = 10.0;

fn role_name(role: FamilyRole) -> &'static str {
    match role {
        FamilyRole::Adult => t!("Adult|family"),
        FamilyRole::Child => t!("Child|family"),
        FamilyRole::Unknown => t!("Member"),
    }
}

fn role_glyph(role: FamilyRole) -> glyphs::Glyph {
    match role {
        FamilyRole::Adult => glyphs::ADULT,
        FamilyRole::Child => glyphs::CHILD,
        FamilyRole::Unknown => glyphs::CONTACTS,
    }
}

fn name_of(p: &Persona, id: SteamId) -> String {
    if p.display_name().is_empty() { id.to_string() } else { p.display_name() }
}

impl AccountPages {
    pub(crate) fn steam_family(&mut self, ui: &mut Ui, t: &Theme, ctx: &mut Ctx) {
        self.sync_family_action(ctx);
        if self.family_notice.is_some() {
            self.family_notice_banner(ui, t);
            s::gap(ui, 6.0);
        }
        if self.family_busy {
            // The buttons are dead until Steam has answered.
            s::note(ui, t!("Updating Steam Family…"));
        }
        if !self.asked[3] {
            self.asked[3] = true;
            ctx.send(Command::LoadFamily { language: language() });
        }
        let status = ctx.state.family.clone();
        let Some(Ok(status)) = status else {
            if not_ready(ui, t, status.as_ref()) {
                self.asked[3] = false;
            }
            return;
        };
        match &status.family {
            Some(family) => self.steam_members(ui, t, ctx, family, status.role == FamilyRole::Adult),
            None => self.steam_no_family(ui, t, ctx, &status),
        }
        self.family_confirm_modal(ui, t, ctx);
    }

    fn steam_no_family(&mut self, ui: &mut Ui, t: &Theme, ctx: &mut Ctx, status: &model::FamilyStatus) {
        for inv in &status.invites {
            let p = ctx.state.persona(inv.inviter);
            let name = name_of(&p, inv.inviter);
            let note = if inv.awaiting_2fa { t!("Awaiting Steam Guard confirmation").to_owned() } else { t!("{name} invited you to their family.", name = &name) };
            let (mut join, mut decline) = (false, false);
            person(ui, t, ctx.state, &p, &name, inv.role, false, &note, |ui| {
                ui.add_enabled_ui(!self.family_busy, |ui| {
                    decline = s::card_button(ui, t!("Decline")).clicked();
                    join = s::card_button(ui, t!("Accept")).clicked();
                });
            });
            if join {
                self.family_busy = true;
                ctx.send(Command::JoinFamily { family_id: inv.family_id, language: language() });
            }
            if decline {
                self.family_confirm = Some(FamilyConfirm::DeclineInvite { family_id: inv.family_id, inviter_name: name });
            }
        }
        s::note(ui, t!("Use the Steam Families feature to enable library sharing, parental controls, and purchase requests for your family."));
        if status.cooldown > 0 {
            s::note(ui, &t!("You can join a family again in {days} days.", days = status.cooldown.div_ceil(86_400)));
        }
        let mut create = false;
        ui.add_enabled_ui(!self.family_busy && status.cooldown == 0, |ui| {
            s::setting(ui, t!("Create family"), "", |ui| {
                s::centered(ui, 42.0, |ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    let ready = !self.family_create_name.trim().is_empty();
                    create = ui.add_enabled_ui(ready, |ui| s::card_button(ui, t!("Create")).clicked()).inner;
                    let width = ui.available_width().min(200.0);
                    s::input(ui, &mut self.family_create_name, t!("New family name"), width, false);
                });
            });
        });
        if create {
            self.family_busy = true;
            ctx.send(Command::CreateFamily { name: self.family_create_name.trim().to_string(), language: language() });
        }
        ui.add_space(8.0);
        if wide_button(ui, t!("Create or Join a Steam Family")) {
            web(MANAGE);
        }
    }

    fn steam_members(&mut self, ui: &mut Ui, t: &Theme, ctx: &mut Ctx, family: &Family, adult: bool) {
        let me = ctx.state.steam_id;
        let (head, _) = ui.allocate_exact_size(vec2(ui.available_width(), 50.0), Sense::hover());
        let color = egui::Color32::from_rgb(0xb8, 0xbc, 0xbf);
        glyphs::paint(ui, Rect::from_min_size(head.min + vec2(4.0, 7.0), vec2(20.0, 20.0)), glyphs::FAMILY, color);
        s::line(ui.painter(), pos2(head.left() + 32.0, head.top() + 17.5), Align::Min, &family.name, w::font_medium(18.0), color);
        if wide_button(ui, t!("Manage your Steam Family")) {
            web(MANAGE);
        }

        s::group_title(ui, t!("Family Members"));
        for m in &family.members {
            let p = ctx.state.persona(m.steam_id);
            let name = name_of(&p, m.steam_id);
            let mut note = t!("Joined {date}", date = date(Some(m.joined).filter(|j| *j > 0)));
            if m.cooldown > 0 {
                note.push_str(&format!(" · {}", t!("can join another family in {days} days", days = m.cooldown.div_ceil(86_400))));
            }
            let (mut remove, mut profile) = (false, false);
            person(ui, t, ctx.state, &p, &name, m.role, m.steam_id == me, &note, |ui| {
                profile = s::card_button(ui, t!("Profile")).clicked();
                if adult && m.steam_id != me {
                    remove = ui.add_enabled_ui(!self.family_busy, |ui| s::card_button(ui, t!("Remove")).clicked()).inner;
                }
            });
            if profile {
                ctx.navigate("profile", Some(m.steam_id.to_string()));
            }
            if remove {
                self.family_confirm = Some(FamilyConfirm::RemoveMember { family_id: family.id, steam_id: m.steam_id, name });
            }
        }
        for (id, role) in &family.invites {
            let p = ctx.state.persona(*id);
            let name = name_of(&p, *id);
            let (mut cancel, mut again) = (false, false);
            person(ui, t, ctx.state, &p, &name, *role, false, t!("Hasn't accepted yet"), |ui| {
                if adult {
                    ui.add_enabled_ui(!self.family_busy, |ui| {
                        again = s::card_button(ui, t!("Resend")).clicked();
                        cancel = s::card_button(ui, t!("Cancel invite")).clicked();
                    });
                }
            });
            if again {
                self.family_busy = true;
                ctx.send(Command::ResendFamilyInvite { family_id: family.id, steam_id: *id });
            }
            if cancel {
                self.family_confirm = Some(FamilyConfirm::CancelInvite { family_id: family.id, steam_id: *id, name });
            }
        }

        ui.add_space(24.0);
        self.steam_manage(ui, ctx, family, adult);
        self.steam_shared(ui, ctx, family);
        self.family_invite_modal(ui, t, ctx, family);
    }

    /// What Aurora can change in the family.
    fn steam_manage(&mut self, ui: &mut Ui, ctx: &mut Ctx, family: &Family, adult: bool) {
        let free = !self.family_busy;
        if adult {
            let (mut start, mut save, mut stop) = (false, false, false);
            if self.family_renaming {
                // The field has a line of its own under the label.
                s::card(ui, |ui| {
                    ui.label(egui::RichText::new(t!("Family name")).font(w::font(14.0)).color(s::TEXT).line_height(Some(18.0)));
                    ui.add_space(8.0);
                    s::centered(ui, 42.0, |ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        stop = s::card_button(ui, t!("Cancel")).clicked();
                        let ready = free && !self.family_rename_text.trim().is_empty();
                        save = ui.add_enabled_ui(ready, |ui| s::card_button(ui, t!("Save")).clicked()).inner;
                        let width = ui.available_width();
                        s::input(ui, &mut self.family_rename_text, "", width, false);
                    });
                });
            } else {
                start = s::setting_value(ui, t!("Family name"), &family.name, |ui| s::card_button(ui, t!("Rename")).clicked());
            }
            if start {
                self.family_rename_text = family.name.clone();
                self.family_renaming = true;
            }
            if stop {
                self.family_renaming = false;
            }
            if save {
                self.family_busy = true;
                ctx.send(Command::RenameFamily { family_id: family.id, name: self.family_rename_text.trim().to_string(), language: language() });
            }
        }
        let places = t!("{n} free spots", n = family.free_spots);
        let help = if family.slot_cooldown > 0 { t!("A new member can join in {days} days.", days = family.slot_cooldown.div_ceil(86_400)) } else { String::new() };
        let invite = s::setting_row(ui, t!("Invite member"), &places, &help, |ui| {
            adult && family.free_spots > 0 && ui.add_enabled_ui(free, |ui| s::card_button(ui, t!("Invite")).clicked()).inner
        });
        if invite {
            self.family_invite_query.clear();
            self.family_invite_role = FamilyRole::Adult;
            self.family_invite_open = true;
        }
        // The last adult cannot leave: the family goes with them.
        let last = adult && family.members.len() <= 1;
        let label = if last { t!("Delete family") } else { t!("Leave family") };
        if s::setting(ui, label, "", |ui| ui.add_enabled_ui(free, |ui| s::card_button(ui, label).clicked()).inner) {
            let (family_id, family_name) = (family.id, family.name.clone());
            self.family_confirm = Some(if last { FamilyConfirm::DeleteFamily { family_id, family_name } } else { FamilyConfirm::Leave { family_id, family_name } });
        }
    }

    /// The games of all members.
    fn steam_shared(&mut self, ui: &mut Ui, ctx: &mut Ctx, family: &Family) {
        let me = ctx.state.steam_id;
        s::group_title(ui, t!("Family library"));
        s::note(ui, &t!("{n} games can be shared", n = family.shared.iter().filter(|a| !a.excluded).count()));
        let width = ui.available_width();
        s::search(ui, &mut self.shared_filter, t!("Search the family library"), width, 36.0);
        ui.add_space(6.0);
        let needle = self.shared_filter.to_lowercase();
        for a in family.shared.iter().filter(|a| needle.is_empty() || a.name.to_lowercase().contains(&needle)) {
            let (row, resp) = ui.allocate_exact_size(vec2(width, 58.0), Sense::click());
            if !ui.is_rect_visible(row) {
                continue;
            }
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &a.name));
            let picture = Rect::from_min_size(row.min + vec2(8.0, 7.5), vec2(98.0, 45.0));
            if !w::paint_cover(ui, picture, &art::header(a.app_id), egui::CornerRadius::ZERO) {
                ui.painter().rect_filled(picture, 0.0, s::MENU);
            }
            let owners: Vec<String> = a.owners.iter().map(|o| if *o == me { t!("you").to_string() } else { ctx.state.persona(*o).display_name() }).collect();
            let mut line = t!("Owned by {names}", names = owners.join(", "));
            if a.excluded {
                line.push_str(&format!(" · {}", t!("can't be shared")));
            }
            let color = if a.excluded { s::TEXT_DEAD } else if resp.hovered() { egui::Color32::WHITE } else { s::TEXT };
            let p = ui.painter().with_clip_rect(ui.clip_rect().intersect(row));
            s::line(&p, pos2(picture.right() + 16.0, row.top() + 19.0), Align::Min, &a.name, w::font_medium(14.0), color);
            s::line(&p, pos2(picture.right() + 16.0, row.top() + 39.0), Align::Min, &line, w::font(12.0), s::TEXT_DIM);
            s::focus(ui, &resp, row, 2.0);
            if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                ctx.navigate("store", Some(a.app_id.to_string()));
            }
        }
    }
}

/// The line under the name of a person: the game, or the state in one word.
pub(crate) fn doing(state: &client::State, p: &Persona) -> String {
    if p.in_game() { crate::shell::status_text(state, p) } else { i18n::tr_dyn(p.state.label()) }
}

/// A button as wide as the page.
fn wide_button(ui: &mut Ui, label: &str) -> bool {
    let width = ui.available_width();
    let clicked = s::button_sized(ui, label, Look::Card, 34.0, 13.0, width).clicked();
    s::gap(ui, 6.0);
    clicked
}

/// The card of a person: picture, name, state and role, `note` under them, and
/// buttons at the right, the last one first.
#[allow(clippy::too_many_arguments)]
fn person(ui: &mut Ui, t: &Theme, state: &client::State, p: &Persona, name: &str, role: FamilyRole, me: bool, note: &str, buttons: impl FnOnce(&mut Ui)) {
    let (card, _) = ui.allocate_exact_size(vec2(ui.available_width(), 108.0), Sense::hover());
    ui.painter().rect_filled(card, 2.0, s::CARD);
    let color = crate::shell::status_color(t, p);
    let picture = Rect::from_min_size(card.min + vec2(18.0, 18.0), vec2(72.0, 72.0));
    s::avatar_in(ui, picture, &art::avatar_full(p.avatar_hash.as_deref()), Some(color));

    let mut side = ui.new_child(UiBuilder::new().max_rect(card.shrink2(vec2(s::card_sides(ui) as f32, 35.0))).layout(Layout::right_to_left(Align::Min)));
    side.spacing_mut().item_spacing.x = 8.0;
    buttons(&mut side);
    let end = side.min_rect().left() - 12.0;

    let painter = ui.painter().with_clip_rect(ui.clip_rect().intersect(card.with_max_x(end)));
    let left = picture.right() + 16.0;
    let glyph = role_glyph(role);
    let role = s::capitals(&painter, role_name(role), w::font_bold(16.0), 0.0, egui::Color32::WHITE);
    let badge = me.then(|| painter.layout_no_wrap(t!("Me|family").to_owned(), w::font_bold(12.0), s::CARD));
    // Role and badge keep their width: the name and the line under it are cut.
    let after = 21.0 + role.size().x + badge.as_ref().map_or(0.0, |text| 10.0 + text.size().x + 28.0);
    let name = s::cut(&painter, name, w::font(14.0), color, end - left - 12.0 - after);
    let name = s::galley(&painter, pos2(left, card.top() + 46.0), Align::Min, name, color);
    let dim = w::mix(s::CARD, color, 0.63);
    let line = s::cut(&painter, &doing(state, p), w::font(12.0), dim, end - left - 36.0 - after);
    let line = s::galley(&painter, pos2(left, card.top() + 62.0), Align::Min, line, dim);
    let note = s::cut(&painter, note, w::font(12.0), s::TEXT_DIM, end - left);
    s::galley(&painter, pos2(left, card.top() + 82.0), Align::Min, note, s::TEXT_DIM);
    let mut x = (name.right() + 12.0).max(line.right() + 36.0);
    let y = card.top() + 54.0;
    glyphs::paint(ui, Rect::from_center_size(pos2(x + 8.0, y), vec2(16.0, 16.0)), glyph, egui::Color32::WHITE);
    x = s::galley(&painter, pos2(x + 21.0, y), Align::Min, role, egui::Color32::WHITE).right();
    if let Some(text) = badge {
        let badge = Rect::from_min_size(pos2(x + 10.0, y - 11.0), vec2(text.size().x + 28.0, 21.0));
        painter.rect_filled(badge, 0.0, t.play);
        s::galley(&painter, badge.center(), Align::Center, text, s::CARD);
    }
    ui.add_space(APART);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_member_has_the_card_of_steam_with_the_role_and_the_badge() {
        let (theme, state) = (Theme::default(), client::State::default());
        let playing = Persona { game_app_id: Some(1145360), game_name: Some("Hades".into()), state: model::PersonaState::Online, ..Default::default() };
        let (texts, rects) = crate::steam::settings_window::painted(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            person(ui, &theme, &state, &Persona::default(), "Ferris", FamilyRole::Adult, true, "", |_| {});
            person(ui, &theme, &state, &playing, "Nova", FamilyRole::Child, false, "", |_| {});
        });
        let cards: Vec<_> = rects.iter().filter(|r| r.1 == s::CARD).map(|r| (r.0.top(), r.0.height())).collect();
        assert_eq!(cards, [(0.0, 108.0), (118.0, 108.0)]);
        let has = |text: &str| texts.iter().filter(|t| *t == text).count();
        assert_eq!((has("Ferris"), has("ADULT"), has("CHILD"), has("Me")), (1, 1, 1, 1));
        assert_eq!((has("Offline"), has("Playing Hades")), (1, 1));
    }

    #[test]
    fn a_long_name_leaves_the_role_and_the_badge_their_place() {
        let (theme, state) = (Theme::default(), client::State::default());
        for name in ["Le Grand Chevalier Noir du Nord", "WWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWW"] {
            let mut end = 0.0;
            let texts = crate::steam::settings_window::placed(|ui| {
                person(ui, &theme, &state, &Persona::default(), name, FamilyRole::Adult, true, "", |ui| {
                    s::card_button(ui, "Profile");
                    end = s::card_button(ui, "Remove").rect.left();
                });
            });
            let at = |text: &str| texts.iter().find(|t| t.0 == text).unwrap_or_else(|| panic!("{text}")).1;
            assert!(at("ADULT").right() < at("Me").left() && at("Me").right() < end, "{name}: {texts:?}");
            assert!(texts[2].1.right() < at("ADULT").left(), "{name}: {texts:?}");
        }
    }
}
