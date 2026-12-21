use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerLevelSceneSetupData")]
cordl_type! {
    #[il2cpp("", "MultiplayerLevelSceneSetupData", feature = "MultiplayerLevelSceneSetupData")]
    class MultiplayerLevelSceneSetupData: crate::GlobalNamespace::SceneSetupData {
        fields {
            pub beatmapKey: crate::GlobalNamespace::BeatmapKey,
            pub hasSong: bool,
        }
        methods {
            ctor fn New(beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>, hasSong: bool);
            inst fn _ctor(beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>, hasSong: bool) = ".ctor";
        }
    }
}
