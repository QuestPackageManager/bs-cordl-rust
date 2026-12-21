use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GameCoreSceneSetupData")]
cordl_type! {
    #[il2cpp("", "GameCoreSceneSetupData", feature = "GameCoreSceneSetupData")]
    class GameCoreSceneSetupData: crate::GlobalNamespace::SceneSetupData {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
