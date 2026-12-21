use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LastUsedBeatmapDataCache")]
cordl_type! {
    #[il2cpp("", "LastUsedBeatmapDataCache", feature = "LastUsedBeatmapDataCache")]
    struct LastUsedBeatmapDataCache {
        fields {
            pub cachedReadonlyBeatmapData: __il::Gc<crate::GlobalNamespace::IReadonlyBeatmapData>,
            pub _beatmapKey: crate::GlobalNamespace::BeatmapKey,
            pub _environmentInfo: __il::Gc<crate::GlobalNamespace::IEnvironmentInfo>,
            pub _gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>,
            pub _playerSpecificSettings: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>,
        }
        methods {
            static fn AreRequiredGameplayModifiersSame(first: __il::Gc<crate::GlobalNamespace::GameplayModifiers>, second: __il::Gc<crate::GlobalNamespace::GameplayModifiers>) -> bool;
            static fn AreRequiredPlayerSettingsSame(first: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>, second: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>) -> bool;
            inst fn AreSameBeatmapDataCached(beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>, environmentInfo: __il::Gc<crate::GlobalNamespace::IEnvironmentInfo>, gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>, playerSpecificSettings: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>) -> bool;
            inst fn _ctor(beatmapData: __il::Gc<crate::GlobalNamespace::IReadonlyBeatmapData>, beatmapKey: crate::GlobalNamespace::BeatmapKey, environmentInfo: __il::Gc<crate::GlobalNamespace::IEnvironmentInfo>, gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>, playerSpecificSettings: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>) = ".ctor";
        }
    }
}
