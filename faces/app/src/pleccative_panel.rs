//! Native App panel for Pleccative Play (acts 1-5 and 42-tree challenge).

use numinous_core::{
    ASSOCIAHEDRON_EDGE_COUNT, ASSOCIAHEDRON_NODE_COUNT, GroupingComparison, PleccativeAct,
    PleccativeSession, RIDICULOUS_THIRD_OPTION_PROMPT, Raster, Ray, SoundSpec, Surface,
    ThreeRayValue, WordKind, pleccative_sound, render_pleccative,
};

fn draw_chrome_text(raster: &mut Raster, text: &str, x: i32, y: i32, scale: i32, muted: bool) {
    struct Ink<'a> {
        raster: &'a mut Raster,
        color: [u8; 3],
    }
    impl Surface for Ink<'_> {
        fn width(&self) -> usize {
            self.raster.width()
        }
        fn height(&self) -> usize {
            self.raster.height()
        }
        fn plot(&mut self, x: i32, y: i32, _mark: char) {
            self.raster.paint(x, y, '#', self.color);
        }
    }
    let role = if muted {
        numinous_core::chrome::Role::TextMuted
    } else {
        numinous_core::chrome::Role::Text
    };
    let color = numinous_core::chrome::rgb(numinous_core::chrome::Appearance::Dark, role);
    numinous_core::draw_text(&mut Ink { raster, color }, text, x, y, scale, '#');
}

/// Interactive App state for Pleccative Play.
#[derive(Debug, Clone)]
pub struct Panel {
    /// Core five-act session.
    pub session: PleccativeSession,
    /// Brief feedback line shown in the footer.
    pub message: String,
    uses_unit_rays: bool,
}

impl Default for Panel {
    fn default() -> Self {
        Self::new()
    }
}

impl Panel {
    /// Open at Act 1.
    #[must_use]
    pub fn new() -> Self {
        let session = PleccativeSession::new();
        Self {
            message: session.act.summary().to_string(),
            session,
            uses_unit_rays: false,
        }
    }

    /// Move to adjacent act (`-1` or `+1`).
    pub fn step_act(&mut self, delta: i32) {
        let current = i32::from(self.session.act.number());
        let next = (current + delta).clamp(1, 5) as u8;
        if let Ok(act) = PleccativeAct::from_number(next) {
            self.session.set_act(act);
            self.message = act.summary().to_string();
        }
    }

    /// Toggle `-3 + 5 + P4` vs `A B C` tokens.
    pub fn toggle_preset(&mut self) {
        self.uses_unit_rays = !self.uses_unit_rays;
        self.session.tokens = if self.uses_unit_rays {
            GroupingComparison::unit_rays_tokens()
        } else {
            GroupingComparison::default_split_tokens()
        };
        self.message = if self.uses_unit_rays {
            "TOKENS: A, B, C (UNIT RAYS)".into()
        } else {
            "TOKENS: -3, +5, P4".into()
        };
    }

    /// Toggle explicit Eisenstein plane mode (`1 + w + w^2 = 0`).
    pub fn toggle_plane(&mut self) {
        self.session.plane_mode = !self.session.plane_mode;
        self.message = if self.session.plane_mode {
            "RULE SWITCHED: EISENSTEIN PLANE Z[W]".into()
        } else {
            "THREE-RAY CANCELLATION ARITHMETIC".into()
        };
    }

    /// Step the Act 3 rotation dial across rays `+`, `-`, `P`.
    pub fn cycle_dial(&mut self) {
        let next_idx = self.session.dial.ray().map_or(0, |r| (r.index() + 1) % 3);
        self.session.dial = ThreeRayValue::unit(Ray::from_index(next_idx));
        self.message = format!("DIAL SET TO {} (ROTATES MOD 3)", self.session.dial);
    }

    /// Rotate to neighbor slot `0..4` in Act 5's 42-tree walk.
    pub fn rotate_slot(&mut self, slot: usize) {
        let neighbors = self.session.challenge.neighbors();
        if let Some(&target) = neighbors.get(slot)
            && self.session.challenge.rotate_to(target).is_ok()
        {
            self.message = format!(
                "TREE {}: {} = {}",
                self.session.challenge.current_tree(),
                self.session.challenge.current_expression(),
                self.session.challenge.current_value()
            );
        }
    }

    /// Undo the previous 42-tree rotation.
    pub fn undo_tree(&mut self) {
        if self.session.challenge.undo().is_ok() {
            self.message = format!("UNDID TO TREE {}", self.session.challenge.current_tree());
        } else {
            self.message = "NO EARLIER TREE ROTATION TO UNDO".into();
        }
    }

    /// Switch between `A B C A B C` and `B C A B C A`.
    pub fn toggle_word(&mut self) {
        let next = match self.session.challenge.word() {
            WordKind::AbcAbc => WordKind::BcaBca,
            WordKind::BcaBca => WordKind::AbcAbc,
        };
        self.session.challenge = numinous_core::AssociahedronChallenge::new(next);
        self.message = format!("42-TREE WORD: {}", next.label());
    }

    /// Unlock the full 42-node / 84-edge graph summary post-play.
    pub fn reveal_graph(&mut self) {
        self.session.challenge.reveal();
        self.message = format!(
            "GRAPH REVEALED: {ASSOCIAHEDRON_NODE_COUNT} TREES, {ASSOCIAHEDRON_EDGE_COUNT} EDGES"
        );
    }

    /// Reset session to Act 1 defaults.
    pub fn reset(&mut self) {
        *self = Self::new();
    }

    /// Audible chord for the active state.
    #[must_use]
    pub fn sound(&self) -> SoundSpec {
        pleccative_sound(&self.session)
    }

    /// Draw the Pleccative Play screen into a fresh raster.
    #[must_use]
    pub fn draw(&self, width: usize, height: usize, controller_hint: Option<&str>) -> Raster {
        let accent = [72, 198, 175];
        let mut raster = Raster::with_accent(width, height, accent);
        if width < 64 || height < 48 {
            return raster;
        }
        render_pleccative(&self.session, &mut raster);
        let scale = ((width / 460).min(height / 320)).clamp(1, 2) as i32;
        let line_h = 10 * scale;
        let x = 10;
        let mut y = 10;

        draw_chrome_text(
            &mut raster,
            &self.session.act.title().to_ascii_uppercase(),
            x,
            y,
            scale,
            false,
        );
        y += line_h;

        if let Ok(comp) = self.session.grouping() {
            let split_line = format!(
                "L: ({}+{})+{}={}   R: {}+({}+{})={}",
                comp.tokens[0],
                comp.tokens[1],
                comp.tokens[2],
                comp.left_result,
                comp.tokens[0],
                comp.tokens[1],
                comp.tokens[2],
                comp.right_result
            );
            draw_chrome_text(&mut raster, &split_line, x, y, scale, true);
            y += line_h;
            let plane_line = format!("EISENSTEIN Z[W]: {}", comp.plane_result.label());
            draw_chrome_text(
                &mut raster,
                &plane_line,
                x,
                y,
                scale,
                !self.session.plane_mode,
            );
        }

        if self.session.act == PleccativeAct::TheRotationDial {
            let prompt_y = (height as i32 - line_h * 4).max(y + line_h);
            draw_chrome_text(
                &mut raster,
                RIDICULOUS_THIRD_OPTION_PROMPT,
                x,
                prompt_y,
                scale,
                true,
            );
        }

        let tree_line = format!(
            "TREE {}/{ASSOCIAHEDRON_NODE_COUNT} [{}]: {} = {}",
            self.session.challenge.current_tree(),
            self.session.challenge.word().label(),
            self.session.challenge.current_expression(),
            self.session.challenge.current_value()
        );
        let footer_y = (height as i32 - line_h * 3).max(line_h * 3);
        draw_chrome_text(&mut raster, &tree_line, x, footer_y, scale, false);

        let controls = controller_hint.unwrap_or(
            "LEFT/RIGHT: ACT  SPACE: PLANE  T: PRESET  R: DIAL  1-4: TREE  Z: UNDO  E: REVEAL  ESC: PAUSE",
        );
        draw_chrome_text(
            &mut raster,
            controls,
            x,
            (height as i32 - line_h - 4).max(footer_y + line_h),
            scale,
            true,
        );
        raster
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_walks_all_acts_toggles_plane_and_steps_trees() {
        let mut panel = Panel::new();
        assert_eq!(panel.session.act, PleccativeAct::TheThirdRay);
        panel.step_act(1);
        assert_eq!(panel.session.act, PleccativeAct::TheParenthesisSplit);
        panel.toggle_preset();
        assert_eq!(
            panel
                .session
                .grouping()
                .unwrap()
                .left_result
                .format_signed(),
            "P1"
        );
        panel.step_act(1);
        panel.cycle_dial();
        panel.step_act(1);
        assert!(panel.session.plane_mode);
        panel.step_act(1);
        panel.rotate_slot(0);
        assert_eq!(panel.session.challenge.visited_count(), 2);
        panel.undo_tree();
        panel.reveal_graph();
        assert!(panel.session.challenge.is_graph_revealed());
        let img = panel.draw(900, 700, None);
        assert_eq!(img.width(), 900);
        let tiny = panel.draw(10, 10, None);
        assert_eq!(tiny.width(), 10);
    }
}
