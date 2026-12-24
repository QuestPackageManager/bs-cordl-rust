use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GameLoader")]
cordl_type! {
    #[il2cpp("", "GameLoader", feature = "GameLoader")]
    class GameLoader: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _context: __il::Gc<crate::Zenject::SceneContext>,
            pub _handle: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<crate::UnityEngine::ResourceManagement::ResourceProviders::SceneInstance>,
        }
        consts {
            kInitSceneAssetLabel: &'static str = "AppInit";
        }
        methods {
            inst fn Awake();
            inst fn HandleSceneContextPostInstall();
            ctor fn New();
            static fn PrewarmSlowFirstCallsInBackground();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
