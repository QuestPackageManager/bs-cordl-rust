use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapDataStrobeFilterTransform")]
cordl_type! {
    #[il2cpp("", "BeatmapDataStrobeFilterTransform", feature = "BeatmapDataStrobeFilterTransform")]
    class BeatmapDataStrobeFilterTransform: __il::Il2CppObject {
        consts {
            kMaxSecondsToConsiderStrobe: f32 = 0.1f32;
        }
        types {
            #[cfg(feature = "BeatmapDataStrobeFilterTransform+StrobeStreakData")]
            pub StrobeStreakData = crate::GlobalNamespace::BeatmapDataStrobeFilterTransform_StrobeStreakData;
        }
        methods {
            static fn CreateTransformedData(beatmapData: __il::Gc<crate::GlobalNamespace::IReadonlyBeatmapData>, environmentIntensityReductionOptions: __il::Gc<crate::GlobalNamespace::EnvironmentIntensityReductionOptions>) -> __il::Gc<crate::GlobalNamespace::IReadonlyBeatmapData>;
            static fn GetFlashAndFadeToBlackEventDataValue(lightColorType: crate::GlobalNamespace::EnvironmentColorType) -> i32;
            static fn GetOnEventDataValue(lightColorType: crate::GlobalNamespace::EnvironmentColorType) -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_BeatmapDataStrobeFilterTransform+StrobeStreakData")]
cordl_type! {
    #[il2cpp("", "BeatmapDataStrobeFilterTransform/StrobeStreakData", feature = "BeatmapDataStrobeFilterTransform+StrobeStreakData")]
    class BeatmapDataStrobeFilterTransform_StrobeStreakData: __il::Il2CppObject {
        fields {
            pub isActive: bool,
            pub strobeStartTime: f32,
            pub startColorType: crate::GlobalNamespace::EnvironmentColorType,
            pub lastSwitchTime: f32,
            pub lastColorType: crate::GlobalNamespace::EnvironmentColorType,
            pub lastIsOn: bool,
            pub originalBasicBeatmapEventData: __il::Gc<crate::GlobalNamespace::BasicBeatmapEventData>,
            pub _foundFirstColoredEventData: bool,
        }
        methods {
            inst fn AddStrobeData(basicBeatmapEventData: __il::Gc<crate::GlobalNamespace::BasicBeatmapEventData>);
            ctor fn New();
            inst fn StartPotentialStrobe(startBasicBeatmapEventData: __il::Gc<crate::GlobalNamespace::BasicBeatmapEventData>);
            inst fn _ctor() = ".ctor";
        }
    }
}
