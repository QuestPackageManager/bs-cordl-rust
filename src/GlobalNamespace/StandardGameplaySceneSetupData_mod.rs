use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_StandardGameplaySceneSetupData")]
cordl_type! {
    #[il2cpp("", "StandardGameplaySceneSetupData", feature = "StandardGameplaySceneSetupData")]
    class StandardGameplaySceneSetupData: crate::GlobalNamespace::SceneSetupData {
        fields {
            pub autoRestart: bool,
            pub beatmapKey: crate::GlobalNamespace::BeatmapKey,
            pub beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>,
            pub gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>,
        }
        methods {
            ctor fn New(autoRestart: bool, beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>, beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>);
            inst fn _ctor(autoRestart: bool, beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>, beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>) = ".ctor";
        }
    }
}
