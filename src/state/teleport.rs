//! Teleport command assembly using `{east}`, `{level}`, `{south}`, `{heading}`, `{dimension}`.

use crate::model::waypoint::Pin;
use crate::ui::ContextItem;

use super::AtlasState;

pub const DEFAULT_TP_POS: &str = "/tp @s {east} {level} {south}";
pub const DEFAULT_TP_FACE: &str = "/tp @s {east} {level} {south} {heading} 0";
pub const DEFAULT_TP_DIM: &str = "/execute in {dimension} run tp @s {east} {level} {south}";

impl AtlasState {
    pub fn teleport_command_for_pos(
        &self,
        east: i32,
        level: i32,
        south: i32,
        heading: Option<i32>,
        dim: Option<&str>,
    ) -> Option<String> {
        let target_dim = match dim {
            Some(explicit) => Some(validate_dimension_id(explicit)?),
            None => None,
        };
        let custom_pos = clean_template(&self.config.tp_pos);
        let custom_face = clean_template(&self.config.tp_face);
        let custom_dim = clean_template(&self.config.tp_dim);

        let template = if target_dim.is_some() {
            if custom_dim.is_empty() {
                DEFAULT_TP_DIM.to_owned()
            } else {
                custom_dim
            }
        } else if heading.is_some() {
            if !custom_face.is_empty() && custom_face != DEFAULT_TP_FACE {
                custom_face
            } else if !custom_pos.is_empty() && custom_pos != DEFAULT_TP_POS {
                custom_pos
            } else {
                DEFAULT_TP_FACE.to_owned()
            }
        } else if custom_pos.is_empty() {
            DEFAULT_TP_POS.to_owned()
        } else {
            custom_pos
        };
        let dim_str = target_dim
            .or_else(|| validate_dimension_id(&self.dimension))
            .unwrap_or("minecraft:overworld");
        let cmd = substitute_tokens(
            &template,
            &east.to_string(),
            &level.to_string(),
            &south.to_string(),
            &heading.unwrap_or(0).to_string(),
            dim_str,
        );
        Some(ensure_slash(cmd))
    }

    pub fn teleport_command_for_pin(&self, pin: &Pin) -> String {
        let level_str = if pin.use_level {
            pin.pos[1].to_string()
        } else {
            "~".to_owned()
        };
        let custom_pos = clean_template(&self.config.tp_pos);
        let custom_face = clean_template(&self.config.tp_face);
        let template = if pin.turn_on_arrival {
            if !custom_face.is_empty() && custom_face != DEFAULT_TP_FACE {
                custom_face
            } else if !custom_pos.is_empty() && custom_pos != DEFAULT_TP_POS {
                custom_pos
            } else {
                DEFAULT_TP_FACE.to_owned()
            }
        } else if custom_pos.is_empty() {
            DEFAULT_TP_POS.to_owned()
        } else {
            custom_pos
        };
        let dim_str = validate_dimension_id(&self.dimension).unwrap_or("minecraft:overworld");
        let cmd = substitute_tokens(
            &template,
            &pin.pos[0].to_string(),
            &level_str,
            &pin.pos[2].to_string(),
            &pin.heading.to_string(),
            dim_str,
        );
        ensure_slash(cmd)
    }

    pub fn viewed_dimension_context_items(&self) -> Vec<ContextItem> {
        vec![
            ContextItem {
                label: "wayfinder.ctx.teleport",
                action: crate::ui::ContextAction::TeleportHere,
            },
            ContextItem {
                label: "wayfinder.ctx.copy_coords",
                action: crate::ui::ContextAction::CopyCoords,
            },
            ContextItem {
                label: "wayfinder.ctx.center",
                action: crate::ui::ContextAction::CenterHere,
            },
        ]
    }

    pub fn current_context_items(&self, target: Option<&crate::ui::PinTarget>) -> Vec<ContextItem> {
        let mut items = vec![
            ContextItem {
                label: "wayfinder.ctx.new_pin",
                action: crate::ui::ContextAction::CreatePin,
            },
            ContextItem {
                label: "wayfinder.ctx.quick_pin",
                action: crate::ui::ContextAction::CreateQuickPin,
            },
        ];
        if let Some(target) = target {
            if !target.paired {
                items.push(ContextItem {
                    label: "wayfinder.ctx.edit_pin",
                    action: crate::ui::ContextAction::EditPin,
                });
                items.push(ContextItem {
                    label: "wayfinder.ctx.mute_pin",
                    action: crate::ui::ContextAction::TogglePin,
                });
            }
            items.push(ContextItem {
                label: "wayfinder.ctx.share_pin",
                action: crate::ui::ContextAction::SharePin,
            });
            if !target.paired {
                items.push(ContextItem {
                    label: "wayfinder.ctx.remove_pin",
                    action: crate::ui::ContextAction::DeletePin,
                });
            }
        }
        items.push(ContextItem {
            label: "wayfinder.ctx.teleport",
            action: crate::ui::ContextAction::TeleportHere,
        });
        items.push(ContextItem {
            label: "wayfinder.ctx.copy_coords",
            action: crate::ui::ContextAction::CopyCoords,
        });
        items.push(ContextItem {
            label: "wayfinder.ctx.center",
            action: crate::ui::ContextAction::CenterHere,
        });
        items
    }
}

fn substitute_tokens(
    template: &str,
    east: &str,
    level: &str,
    south: &str,
    heading: &str,
    dimension: &str,
) -> String {
    template
        .replace("{east}", east)
        .replace("{level}", level)
        .replace("{south}", south)
        .replace("{heading}", heading)
        .replace("{dimension}", dimension)
}

fn clean_template(raw: &str) -> String {
    raw.chars()
        .filter(|c| !c.is_control())
        .collect::<String>()
        .trim()
        .to_owned()
}

fn ensure_slash(cmd: String) -> String {
    if cmd.starts_with('/') {
        cmd
    } else {
        format!("/{cmd}")
    }
}

fn validate_dimension_id(dim: &str) -> Option<&str> {
    if dim.is_empty() || dim.len() > 128 {
        return None;
    }
    let mut parts = dim.split(':');
    let ns = parts.next()?;
    let path = parts.next()?;
    if parts.next().is_some() || ns.is_empty() || path.is_empty() {
        return None;
    }
    let ns_ok = ns
        .bytes()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'.' | b'-'));
    let path_ok = path.bytes().all(|b| {
        b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'.' | b'/' | b'-')
    });
    if ns_ok && path_ok { Some(dim) } else { None }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn teleport_templates_substitute_tokens() {
        let mut st = AtlasState::new();
        assert_eq!(
            st.teleport_command_for_pos(10, 64, -5, None, None)
                .as_deref(),
            Some("/tp @s 10 64 -5")
        );
        assert_eq!(
            st.teleport_command_for_pos(10, 64, -5, Some(90), None)
                .as_deref(),
            Some("/tp @s 10 64 -5 90 0")
        );
        assert_eq!(
            st.teleport_command_for_pos(10, 64, -5, None, Some("minecraft:the_nether"))
                .as_deref(),
            Some("/execute in minecraft:the_nether run tp @s 10 64 -5")
        );
        st.config.tp_pos = "warp {east},{level},{south}\n".to_owned();
        assert_eq!(
            st.teleport_command_for_pos(1, 2, 3, None, None).as_deref(),
            Some("/warp 1,2,3")
        );
        assert_eq!(
            st.teleport_command_for_pos(1, 2, 3, Some(45), None)
                .as_deref(),
            Some("/warp 1,2,3")
        );
        st.config.tp_dim =
            "/execute in {dimension} run tp @s {east} {level} {south} {heading} 0".to_owned();
        assert_eq!(
            st.teleport_command_for_pos(1, 2, 3, Some(90), Some("minecraft:the_end"))
                .as_deref(),
            Some("/execute in minecraft:the_end run tp @s 1 2 3 90 0")
        );
    }

    #[test]
    fn unsafe_dimension_ids_cannot_inject_commands() {
        assert_eq!(
            validate_dimension_id("minecraft:the_nether"),
            Some("minecraft:the_nether")
        );
        assert_eq!(validate_dimension_id("evil run command"), None);
        assert_eq!(validate_dimension_id("Minecraft:Overworld"), None);
        assert_eq!(validate_dimension_id("minecraft:a:b"), None);
        assert_eq!(validate_dimension_id("overworld"), None);
        assert_eq!(validate_dimension_id(":overworld"), None);
        assert_eq!(validate_dimension_id("minecraft:"), None);
        let mut st = AtlasState::new();
        st.dimension = "minecraft:the_end".to_owned();
        assert_eq!(
            st.teleport_command_for_pos(0, 64, 0, None, Some("bad dim\n")),
            None
        );
    }
}
