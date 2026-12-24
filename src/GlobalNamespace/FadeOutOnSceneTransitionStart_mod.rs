use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FadeOutOnSceneTransitionStart")]
cordl_type! {
    #[il2cpp("", "FadeOutOnSceneTransitionStart", feature = "FadeOutOnSceneTransitionStart")]
    class FadeOutOnSceneTransitionStart: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _fadeInOut: __il::Gc<crate::GlobalNamespace::FadeInOutController>,
            pub _gameScenesManager: __il::Gc<crate::GlobalNamespace::GameScenesManager>,
        }
        methods {
            inst fn HandleGameScenesManagerTransitionDidStart(sceneTransitionType: crate::GlobalNamespace::GameScenesManager_SceneTransitionType, duration: f32);
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
