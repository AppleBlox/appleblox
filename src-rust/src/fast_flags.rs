use serde_json::{Map, Value};
use std::collections::BTreeSet;

const ALLOWED_FLAGS: &[&str] = &[
    "DFIntCSGLevelOfDetailSwitchingDistance",
    "DFIntCSGLevelOfDetailSwitchingDistanceL12",
    "DFIntCSGLevelOfDetailSwitchingDistanceL23",
    "DFIntCSGLevelOfDetailSwitchingDistanceL34",
    "FFlagHandleAltEnterFullscreenManually",
    "DFFlagTextureQualityOverrideEnabled",
    "DFIntTextureQualityOverride",
    "FIntDebugForceMSAASamples",
    "DFFlagDisableDPIScale",
    "FFlagDebugGraphicsPreferD3D11",
    "FFlagDebugSkyGray",
    "DFFlagDebugPauseVoxelizer",
    "DFIntDebugFRMQualityLevelOverride",
    "DFIntDebugDynamicRenderKiloPixels",
    "FIntFRMMaxGrassDistance",
    "FIntFRMMinGrassDistance",
    "FFlagDebugGraphicsPreferVulkan",
    "FFlagDebugGraphicsPreferOpenGL",
    "FFlagDebugGraphicsDisableMetal",
    "FFlagDebugGraphicsPreferMetal",
    "FIntGrassMovementReducedMotionFactor",
];

#[derive(Debug, PartialEq)]
pub struct ValidationResult {
    pub valid_flags: Map<String, Value>,
    pub invalid_flags: Map<String, Value>,
}

pub fn allowed_flags() -> &'static [&'static str] {
    ALLOWED_FLAGS
}

pub fn validate_batch(flags: &Map<String, Value>) -> ValidationResult {
    let allowed = ALLOWED_FLAGS.iter().copied().collect::<BTreeSet<_>>();
    let mut valid_flags = Map::new();
    let mut invalid_flags = Map::new();

    for (name, value) in flags {
        if allowed.contains(name.as_str()) {
            valid_flags.insert(name.clone(), value.clone());
        } else {
            invalid_flags.insert(name.clone(), value.clone());
        }
    }

    ValidationResult {
        valid_flags,
        invalid_flags,
    }
}

#[cfg(test)]
mod tests {
    use super::{allowed_flags, validate_batch};
    use serde_json::json;

    #[test]
    fn splits_allowed_and_unknown_flags_without_changing_values() {
        let flags = json!({
            "FFlagDebugGraphicsPreferMetal": true,
            "DFIntTextureQualityOverride": 5,
            "UnknownFlag": "value"
        })
        .as_object()
        .expect("test value should be an object")
        .clone();

        let result = validate_batch(&flags);

        assert_eq!(result.valid_flags.len(), 2);
        assert_eq!(result.valid_flags["FFlagDebugGraphicsPreferMetal"], true);
        assert_eq!(result.valid_flags["DFIntTextureQualityOverride"], 5);
        assert_eq!(result.invalid_flags.len(), 1);
        assert_eq!(result.invalid_flags["UnknownFlag"], "value");
    }

    #[test]
    fn exposes_the_same_allowlist_used_by_validation() {
        assert!(allowed_flags().contains(&"FFlagDebugGraphicsPreferMetal"));
        assert_eq!(allowed_flags().len(), 21);
    }
}
