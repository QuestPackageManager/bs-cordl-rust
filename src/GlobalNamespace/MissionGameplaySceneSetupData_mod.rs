use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MissionGameplaySceneSetupData")]
cordl_type! {
    #[il2cpp("", "MissionGameplaySceneSetupData", feature = "MissionGameplaySceneSetupData")]
    class MissionGameplaySceneSetupData: crate::GlobalNamespace::SceneSetupData {
        fields {
            pub missionObjectives: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MissionObjective>>>,
            pub autoRestart: bool,
            pub beatmapKey: crate::GlobalNamespace::BeatmapKey,
            pub beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>,
            pub gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>,
            pub backButtonText: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(missionObjectives: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MissionObjective>>>, autoRestart: bool, beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>, beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>, backButtonText: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(missionObjectives: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MissionObjective>>>, autoRestart: bool, beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>, beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>, backButtonText: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
