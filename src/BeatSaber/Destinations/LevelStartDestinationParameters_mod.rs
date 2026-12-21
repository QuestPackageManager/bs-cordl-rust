use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Destinations+LevelStartDestinationParameters")]
cordl_type! {
    #[il2cpp("BeatSaber.Destinations", "LevelStartDestinationParameters", feature = "BeatSaber+Destinations+LevelStartDestinationParameters")]
    class LevelStartDestinationParameters: __il::Il2CppObject {
        fields {
            pub levelStartSource: crate::BeatSaber::Destinations::LevelStartSource,
            pub beatmapKey: crate::GlobalNamespace::BeatmapKey,
            pub environmentOverride: __il::Gc<crate::BeatSaber::Destinations::GameplayEnvironmentOverride>,
            pub gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>,
            pub customPlayerSpecificSettings: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>,
            pub practiceSettings: __il::Gc<crate::GlobalNamespace::PracticeSettings>,
        }
        methods {
            ctor fn New_0();
            ctor fn New_LevelStartSource_BeatmapKey_GameplayEnvironmentOverride_GameplayModifiers_PlayerSpecificSettings_PracticeSettings1(levelStartSource: crate::BeatSaber::Destinations::LevelStartSource, beatmapKey: crate::GlobalNamespace::BeatmapKey, environmentOverride: __il::Gc<crate::BeatSaber::Destinations::GameplayEnvironmentOverride>, gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>, customPlayerSpecificSettings: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>, practiceSettings: __il::Gc<crate::GlobalNamespace::PracticeSettings>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_LevelStartSource_BeatmapKey_GameplayEnvironmentOverride_GameplayModifiers_PlayerSpecificSettings_PracticeSettings1(levelStartSource: crate::BeatSaber::Destinations::LevelStartSource, beatmapKey: crate::GlobalNamespace::BeatmapKey, environmentOverride: __il::Gc<crate::BeatSaber::Destinations::GameplayEnvironmentOverride>, gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>, customPlayerSpecificSettings: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>, practiceSettings: __il::Gc<crate::GlobalNamespace::PracticeSettings>) = ".ctor";
        }
    }
}
