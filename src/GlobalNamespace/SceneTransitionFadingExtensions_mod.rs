use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SceneTransitionFadingExtensions")]
cordl_type! {
    #[il2cpp("", "SceneTransitionFadingExtensions", feature = "SceneTransitionFadingExtensions")]
    class SceneTransitionFadingExtensions: __il::Il2CppObject {
        methods {
            static fn ShouldFadeOnSceneTransition(sceneTransitionType: crate::GlobalNamespace::GameScenesManager_SceneTransitionType) -> bool;
        }
    }
}
