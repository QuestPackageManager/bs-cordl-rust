use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_StopPreviewPlayerOnTransitionDidFinish")]
cordl_type! {
    #[il2cpp("", "StopPreviewPlayerOnTransitionDidFinish", feature = "StopPreviewPlayerOnTransitionDidFinish")]
    class StopPreviewPlayerOnTransitionDidFinish: crate::UnityEngine::MonoBehaviour {
        fields {
            pub _songPreviewPlayer: __il::Gc<crate::GlobalNamespace::SongPreviewPlayer>,
            pub _gameScenesManager: __il::Gc<crate::GlobalNamespace::GameScenesManager>,
        }
        methods {
            inst fn HandleTransitionDidFinish(transitionType: crate::GlobalNamespace::GameScenesManager_SceneTransitionType, transitionSetupDataSo: __il::Gc<crate::GlobalNamespace::ScenesTransitionSetupDataSO>, diContainer: __il::Gc<crate::Zenject::DiContainer>);
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
