use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapDataCache")]
cordl_type! {
    #[il2cpp("", "BeatmapDataCache", feature = "BeatmapDataCache")]
    class BeatmapDataCache: __il::Il2CppObject {
        fields {
            pub transformedBeatmapDataTask: __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::GlobalNamespace::IReadonlyBeatmapData>>>,
            pub _key: crate::GlobalNamespace::BeatmapDataCache_CacheKey,
        }
        types {
            #[cfg(feature = "BeatmapDataCache+CacheKey")]
            pub CacheKey = crate::GlobalNamespace::BeatmapDataCache_CacheKey;
        }
        methods {
            inst fn AreSameBeatmapDataCached(key: __il::ByRef<crate::GlobalNamespace::BeatmapDataCache_CacheKey>) -> bool;
            ctor fn New(key: __il::ByRef<crate::GlobalNamespace::BeatmapDataCache_CacheKey>, transformedBeatmapDataTask: __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::GlobalNamespace::IReadonlyBeatmapData>>>);
            inst fn _ctor(key: __il::ByRef<crate::GlobalNamespace::BeatmapDataCache_CacheKey>, transformedBeatmapDataTask: __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::GlobalNamespace::IReadonlyBeatmapData>>>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BeatmapDataCache+CacheKey")]
cordl_type! {
    #[il2cpp("", "BeatmapDataCache/CacheKey", feature = "BeatmapDataCache+CacheKey")]
    struct BeatmapDataCache_CacheKey {
        implements {
            crate::System::IEquatable_1<crate::GlobalNamespace::BeatmapDataCache_CacheKey>,
        }
        fields {
            pub _beatmapKey: crate::GlobalNamespace::BeatmapKey,
            pub _environmentInfo: __il::Gc<crate::GlobalNamespace::IEnvironmentInfo>,
            pub _gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>,
            pub _leftHanded: bool,
            pub _effectsFilterPreset: crate::GlobalNamespace::EnvironmentEffectsFilterPreset,
            pub _screenDisplacementEffects: bool,
            pub _beatmapLevelDataVersion: crate::GlobalNamespace::BeatmapLevelDataVersion,
        }
        methods {
            inst fn Equals_BeatmapDataCache_CacheKey0(other: crate::GlobalNamespace::BeatmapDataCache_CacheKey) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn _ctor(beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>, environmentInfo: __il::Gc<crate::GlobalNamespace::IEnvironmentInfo>, gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>, playerSpecificSettings: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>, beatmapLevelDataVersion: crate::GlobalNamespace::BeatmapLevelDataVersion, screenDisplacementEffects: bool) = ".ctor";
        }
    }
}
