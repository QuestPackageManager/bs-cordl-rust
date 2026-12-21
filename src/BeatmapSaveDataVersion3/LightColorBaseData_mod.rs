use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataVersion3+LightColorBaseData")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataVersion3", "LightColorBaseData", feature = "BeatmapSaveDataVersion3+LightColorBaseData")]
    class LightColorBaseData: __il::Il2CppObject {
        fields {
            pub b: f32,
            pub i: crate::BeatmapSaveDataVersion3::TransitionType,
            pub c: crate::BeatmapSaveDataCommon::EnvironmentColorType,
            pub s: f32,
            pub f: i32,
            pub sb: f32,
            pub sf: i32,
        }
        methods {
            ctor fn New(beat: f32, transitionType: crate::BeatmapSaveDataVersion3::TransitionType, colorType: crate::BeatmapSaveDataCommon::EnvironmentColorType, brightness: f32, strobeFrequency: i32, strobeBrightness: f32, strobeFade: bool);
            inst fn _ctor(beat: f32, transitionType: crate::BeatmapSaveDataVersion3::TransitionType, colorType: crate::BeatmapSaveDataCommon::EnvironmentColorType, brightness: f32, strobeFrequency: i32, strobeBrightness: f32, strobeFade: bool) = ".ctor";
            inst fn get_beat() -> f32;
            inst fn get_brightness() -> f32;
            inst fn get_colorType() -> crate::BeatmapSaveDataCommon::EnvironmentColorType;
            inst fn get_strobeBeatFrequency() -> i32;
            inst fn get_strobeBrightness() -> f32;
            inst fn get_strobeFade() -> bool;
            inst fn get_transitionType() -> crate::BeatmapSaveDataVersion3::TransitionType;
        }
    }
}
