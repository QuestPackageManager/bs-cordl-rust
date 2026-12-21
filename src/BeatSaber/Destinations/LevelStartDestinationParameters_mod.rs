use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Destinations+LevelStartDestinationParameters")]
cordl_type! {
    #[il2cpp("BeatSaber.Destinations", "LevelStartDestinationParameters", feature = "BeatSaber+Destinations+LevelStartDestinationParameters")]
    class LevelStartDestinationParameters: __il::Il2CppObject {
        fields {
            pub gameMode: crate::BeatSaber::Destinations::GameMode,
            pub beatmapKey: __il::Gc<crate::BeatSaber::Destinations::SimpleBeatmapKey>,
            pub environmentOverride: __il::Gc<crate::BeatSaber::Destinations::GameplayEnvironmentOverride>,
            pub gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>,
            pub customPlayerSpecificSettings: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>,
            pub practiceSettings: __il::Gc<crate::GlobalNamespace::PracticeSettings>,
            pub additionalInformation: __il::Gc<crate::GlobalNamespace::GameplayAdditionalInformation>,
        }
        methods {
            ctor fn New_0();
            ctor fn New_GameMode_SimpleBeatmapKey_GameplayEnvironmentOverride_GameplayModifiers_PlayerSpecificSettings_PracticeSettings_GameplayAdditionalInformation1(gameMode: crate::BeatSaber::Destinations::GameMode, beatmapKey: __il::Gc<crate::BeatSaber::Destinations::SimpleBeatmapKey>, environmentOverride: __il::Gc<crate::BeatSaber::Destinations::GameplayEnvironmentOverride>, gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>, customPlayerSpecificSettings: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>, practiceSettings: __il::Gc<crate::GlobalNamespace::PracticeSettings>, additionalInformation: __il::Gc<crate::GlobalNamespace::GameplayAdditionalInformation>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_GameMode_SimpleBeatmapKey_GameplayEnvironmentOverride_GameplayModifiers_PlayerSpecificSettings_PracticeSettings_GameplayAdditionalInformation1(gameMode: crate::BeatSaber::Destinations::GameMode, beatmapKey: __il::Gc<crate::BeatSaber::Destinations::SimpleBeatmapKey>, environmentOverride: __il::Gc<crate::BeatSaber::Destinations::GameplayEnvironmentOverride>, gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>, customPlayerSpecificSettings: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>, practiceSettings: __il::Gc<crate::GlobalNamespace::PracticeSettings>, additionalInformation: __il::Gc<crate::GlobalNamespace::GameplayAdditionalInformation>) = ".ctor";
        }
    }
}
