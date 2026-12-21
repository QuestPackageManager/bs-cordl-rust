use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_RunLevelMenuDestination")]
cordl_type! {
    #[il2cpp("", "RunLevelMenuDestination", feature = "RunLevelMenuDestination")]
    class RunLevelMenuDestination: crate::GlobalNamespace::MenuDestination {
        fields {
            pub beatmapLevelPack: __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>,
            pub beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>,
            pub beatmapDifficulty: crate::GlobalNamespace::BeatmapDifficulty,
            pub beatmapCharacteristic: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>,
            pub gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>,
            pub practice: bool,
            pub startSongTime: f32,
            pub songSpeedMultiplier: f32,
            pub overrideEnvironments: bool,
            pub environmentType: __il::Gc<__il::Il2CppString>,
            pub environmentName: __il::Gc<__il::Il2CppString>,
            pub quitAppAfterRun: bool,
        }
        methods {
            ctor fn New(beatmapLevelPack: __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>, beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, beatmapDifficulty: crate::GlobalNamespace::BeatmapDifficulty, beatmapCharacteristic: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>, gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>, practice: bool, startSongTime: f32, songSpeedMultiplier: f32, overrideEnvironments: bool, environmentType: __il::Gc<__il::Il2CppString>, environmentName: __il::Gc<__il::Il2CppString>, quitAppAfterRun: bool);
            inst fn _ctor(beatmapLevelPack: __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>, beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, beatmapDifficulty: crate::GlobalNamespace::BeatmapDifficulty, beatmapCharacteristic: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>, gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>, practice: bool, startSongTime: f32, songSpeedMultiplier: f32, overrideEnvironments: bool, environmentType: __il::Gc<__il::Il2CppString>, environmentName: __il::Gc<__il::Il2CppString>, quitAppAfterRun: bool) = ".ctor";
        }
    }
}
