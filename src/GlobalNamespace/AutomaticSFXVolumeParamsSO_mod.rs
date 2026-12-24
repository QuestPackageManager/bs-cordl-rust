use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AutomaticSFXVolumeParamsSO")]
cordl_type! {
    #[il2cpp("", "AutomaticSFXVolumeParamsSO", feature = "AutomaticSFXVolumeParamsSO")]
    class AutomaticSFXVolumeParamsSO: crate::UnityEngine::ScriptableObject, marker = UnityObject {
        fields {
            pub _musicVolumeMultiplier: f32,
            pub _threshold: f32,
            pub _impact: f32,
            pub _attackTime: f32,
            pub _releaseTime: f32,
            pub _minVolume: f32,
            pub _maxVolume: f32,
            pub _volumeSmooth: f32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_attackTime() -> f32;
            inst fn get_impact() -> f32;
            inst fn get_maxVolume() -> f32;
            inst fn get_minVolume() -> f32;
            inst fn get_musicVolumeMultiplier() -> f32;
            inst fn get_releaseTime() -> f32;
            inst fn get_threshold() -> f32;
            inst fn get_volumeSmooth() -> f32;
        }
    }
}
