use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapEventDataLightsExtensions")]
cordl_type! {
    #[il2cpp("", "BeatmapEventDataLightsExtensions", feature = "BeatmapEventDataLightsExtensions")]
    class BeatmapEventDataLightsExtensions: __il::Il2CppObject {
        types {
            #[cfg(feature = "BeatmapEventDataLightsExtensions+LightSwitchEventEffectDataValues")]
            pub LightSwitchEventEffectDataValues = crate::GlobalNamespace::BeatmapEventDataLightsExtensions_LightSwitchEventEffectDataValues;
        }
        methods {
            static fn GetLightColorTypeFromEventDataValue(beatmapEventValue: i32) -> crate::GlobalNamespace::EnvironmentColorType;
            static fn HasFixedDurationLightSwitchEventDataValue_BasicBeatmapEventData0(basicBeatmapEventData: __il::Gc<crate::GlobalNamespace::BasicBeatmapEventData>) -> bool = "HasFixedDurationLightSwitchEventDataValue";
            static fn HasFixedDurationLightSwitchEventDataValue_i32_1(beatmapEventValue: i32) -> bool = "HasFixedDurationLightSwitchEventDataValue";
            static fn HasLightFadeEventDataValue(basicBeatmapEventData: __il::Gc<crate::GlobalNamespace::BasicBeatmapEventData>) -> bool;
            static fn LightColorTypeFromEventDataValue(basicBeatmapEventData: __il::Gc<crate::GlobalNamespace::BasicBeatmapEventData>) -> crate::GlobalNamespace::EnvironmentColorType;
        }
    }
}
#[cfg(feature = "cordl_class_BeatmapEventDataLightsExtensions+LightSwitchEventEffectDataValues")]
cordl_type! {
    #[il2cpp("", "BeatmapEventDataLightsExtensions/LightSwitchEventEffectDataValues", feature = "BeatmapEventDataLightsExtensions+LightSwitchEventEffectDataValues")]
    class BeatmapEventDataLightsExtensions_LightSwitchEventEffectDataValues: __il::Il2CppObject {
        consts {
            kFadeA: i32 = 4i32;
            kFadeB: i32 = 8i32;
            kFadeW: i32 = 12i32;
            kFlashAndFadeToBlack: i32 = -1i32;
            kFlashAndFadeToBlackA: i32 = 3i32;
            kFlashAndFadeToBlackB: i32 = 7i32;
            kFlashAndFadeToBlackW: i32 = 11i32;
            kHighlightA: i32 = 2i32;
            kHighlightB: i32 = 6i32;
            kHighlightW: i32 = 10i32;
            kOff: i32 = 0i32;
            kOnA: i32 = 1i32;
            kOnB: i32 = 5i32;
            kOnW: i32 = 9i32;
        }
    }
}
