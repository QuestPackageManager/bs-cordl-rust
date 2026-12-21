use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LightColorBaseData")]
cordl_type! {
    #[il2cpp("", "LightColorBaseData", feature = "LightColorBaseData")]
    class LightColorBaseData: __il::Il2CppObject {
        fields {
            pub beat: f32,
            pub usePreviousValue: bool,
            pub easeType: crate::GlobalNamespace::EaseType,
            pub colorType: crate::GlobalNamespace::EnvironmentColorType,
            pub brightness: f32,
            pub strobeBeatFrequency: i32,
            pub strobeBrightness: f32,
            pub strobeFade: bool,
        }
        methods {
            ctor fn New(beat: f32, usePreviousValue: bool, easeType: crate::GlobalNamespace::EaseType, colorType: crate::GlobalNamespace::EnvironmentColorType, brightness: f32, strobeBeatFrequency: i32, strobeBrightness: f32, strobeFade: bool);
            inst fn _ctor(beat: f32, usePreviousValue: bool, easeType: crate::GlobalNamespace::EaseType, colorType: crate::GlobalNamespace::EnvironmentColorType, brightness: f32, strobeBeatFrequency: i32, strobeBrightness: f32, strobeFade: bool) = ".ctor";
        }
    }
}
