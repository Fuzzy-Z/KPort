//! Sherex AMD: graphics presets (Ultra / Alto / Médio / Baixo) of the title's F10 settings, and the
//! one each PC gets by its card ([`recommended`]).
//!
//! Rule for whoever changes these (see CLAUDE.md, "Presets"): fps first, the picture kept good.
//! Médio is the configuration measured on the reference RX 6600 8 GB (fps held, the card inside
//! its budget); the others step from it. Before the game starts the recommended preset fills the
//! options the player has not set (`process::apply_sherex_settings`); a preset picked in the
//! launcher writes all of its options.

use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Tier {
    Ultra,
    Alto,
    Medio,
    Baixo,
}

impl Tier {
    pub const ALL: [Tier; 4] = [Tier::Ultra, Tier::Alto, Tier::Medio, Tier::Baixo];

    /// The preset's options, in the title's settings.ini names and values.
    pub fn settings(self) -> &'static [(&'static str, &'static str)] {
        match self {
            Tier::Ultra => ULTRA,
            Tier::Alto => ALTO,
            Tier::Medio => MEDIO,
            Tier::Baixo => BAIXO,
        }
    }
}

/// Cards of 16 GB and more (RX 6800 and up, RX 7800 XT and up, RX 9070): everything high, the
/// upscaler at quality.
const ULTRA: &[(&str, &str)] = &[
    ("upscaler", "fsr"),
    ("upscaler_mode", "quality"),
    ("texture_detail", "full"),
    ("directional_shadow_quality", "high"),
    ("local_shadow_quality", "high"),
    ("mirror_quality", "high"),
    ("particle_quality", "high"),
    ("reflection_quality", "high"),
    ("volumetrics_quality", "high"),
    ("water_quality", "high"),
    ("alpha_transmission", "high"),
    ("decal_quality", "high"),
    ("deepsurface_quality", "high"),
    ("grass_lod", "1"),
    ("lod_scale", "1"),
    ("rt_directional_shadows", "high"),
    ("rt_local_shadows", "high"),
    ("rt_lod_light_shadows", "on"),
    ("rt_dynamic_shadows", "on"),
    ("bvh_quality", "high"),
    ("reflex", "off"),
];

/// Cards of 10-12 GB (RX 6700 XT, RX 7700 XT, RX 6750 XT): full textures, the costly passes at
/// medium.
const ALTO: &[(&str, &str)] = &[
    ("upscaler", "fsr"),
    ("upscaler_mode", "quality"),
    ("texture_detail", "full"),
    ("directional_shadow_quality", "high"),
    ("local_shadow_quality", "medium"),
    ("mirror_quality", "medium"),
    ("particle_quality", "medium"),
    ("reflection_quality", "medium"),
    ("volumetrics_quality", "medium"),
    ("water_quality", "high"),
    ("alpha_transmission", "medium"),
    ("decal_quality", "high"),
    ("deepsurface_quality", "medium"),
    ("grass_lod", "0.75"),
    ("lod_scale", "1"),
    ("rt_directional_shadows", "medium"),
    ("rt_local_shadows", "medium"),
    ("rt_lod_light_shadows", "on"),
    ("rt_dynamic_shadows", "on"),
    ("bvh_quality", "medium"),
    ("reflex", "off"),
];

/// Cards of 8 GB (RX 6600 / 6600 XT / 6650 XT / 7600): the configuration measured on the RX 6600
/// (what `process` wrote for unset options on 8 GB cards since 1.10.28). 1.16.28: full textures,
/// with the engine's streaming pressure thinning the far ones first while the card is past its
/// target and at the system's budget (one level down took the nearest ones too; RX 6600, 12/12
/// tests 25-30).
const MEDIO: &[(&str, &str)] = &[
    ("upscaler", "fsr"),
    ("upscaler_mode", "quality"),
    ("texture_detail", "full"),
    ("directional_shadow_quality", "medium"),
    ("mirror_quality", "low"),
    ("particle_quality", "low"),
    ("reflection_quality", "low"),
    ("volumetrics_quality", "medium"),
    ("water_quality", "medium"),
    ("alpha_transmission", "medium"),
    ("decal_quality", "medium"),
    ("deepsurface_quality", "medium"),
    ("grass_lod", "0.5"),
    // Aiming turns the depth-of-field blur on: its passes cost fps and hitch the first aims.
    ("depth_of_field", "off"),
    ("reflex", "off"),
];

/// Cards under 8 GB or older ones (RX 5000, RX 400/500, RX 6500 XT): everything low, the upscaler
/// at performance; textures two levels down so the card stays inside its memory.
const BAIXO: &[(&str, &str)] = &[
    ("upscaler", "fsr"),
    ("upscaler_mode", "performance"),
    ("texture_detail", "2 levels down"),
    ("directional_shadow_quality", "low"),
    ("local_shadow_quality", "low"),
    ("mirror_quality", "low"),
    ("particle_quality", "low"),
    ("reflection_quality", "low"),
    ("volumetrics_quality", "low"),
    ("water_quality", "low"),
    ("alpha_transmission", "low"),
    ("decal_quality", "low"),
    ("deepsurface_quality", "low"),
    ("grass_lod", "0.25"),
    ("lod_scale", "0.75"),
    ("rt_directional_shadows", "low"),
    ("rt_local_shadows", "low"),
    ("rt_lod_light_shadows", "off"),
    ("rt_dynamic_shadows", "off"),
    ("bvh_quality", "low"),
    ("depth_of_field", "off"),
    ("reflex", "off"),
];

/// The preset for a card with `vram` bytes of its own memory (0: unknown) named `gpu`.
pub fn recommended(vram: usize, gpu: &str) -> Tier {
    const GIB: usize = 1 << 30;
    if crate::updater::older_amd(gpu) {
        return Tier::Baixo;
    }
    // DXGI gives a little under the card's size (an 8 GB card: ~7.9 GiB).
    match vram {
        0 => Tier::Medio,
        v if v >= 15 * GIB => Tier::Ultra,
        v if v >= 10 * GIB => Tier::Alto,
        v if v >= 7 * GIB => Tier::Medio,
        _ => Tier::Baixo,
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Presets {
    pub recommended: Tier,
    pub presets: Vec<(Tier, Vec<(String, String)>)>,
}

/// Every preset and the one for this PC, for the launcher's Play page.
pub fn list() -> Presets {
    let hw = crate::hardware::detect();
    Presets {
        recommended: recommended(hw.vram(), hw.gpu.as_deref().unwrap_or("")),
        presets: Tier::ALL
            .iter()
            .map(|t| (*t, t.settings().iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned())).collect()))
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const GIB: usize = 1 << 30;

    #[test]
    fn each_card_gets_its_preset() {
        assert_eq!(recommended(16 * GIB - (200 << 20), "AMD Radeon RX 6800 XT"), Tier::Ultra);
        assert_eq!(recommended(12 * GIB - (200 << 20), "AMD Radeon RX 6700 XT"), Tier::Alto);
        assert_eq!(recommended(8146 << 20, "AMD Radeon RX 6600"), Tier::Medio);
        assert_eq!(recommended(4 * GIB, "AMD Radeon RX 6500 XT"), Tier::Baixo);
        assert_eq!(recommended(8 * GIB, "AMD Radeon RX 5700 XT"), Tier::Baixo);
        assert_eq!(recommended(0, ""), Tier::Medio);
    }

    #[test]
    fn every_preset_uses_known_options_with_known_values() {
        let defs = larp_game_values();
        for tier in Tier::ALL {
            for (key, value) in tier.settings() {
                let choices = defs.iter().find(|(k, _)| k == key).map(|(_, c)| c.clone());
                let choices = choices.unwrap_or_else(|| panic!("{tier:?}: {key} is no setting"));
                assert!(choices.iter().any(|c| c == value), "{tier:?}: {key}={value} is no choice of {choices:?}");
            }
        }
    }

    fn larp_game_values() -> Vec<(String, Vec<String>)> {
        crate::settings::definitions()
            .into_iter()
            .map(|d| (d.key.to_string(), d.choices.iter().map(|c| c.to_string()).collect()))
            .collect()
    }
}
