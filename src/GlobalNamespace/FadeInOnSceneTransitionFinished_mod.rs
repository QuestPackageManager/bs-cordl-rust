use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FadeInOnSceneTransitionFinished")]
cordl_type! {
    #[il2cpp("", "FadeInOnSceneTransitionFinished", feature = "FadeInOnSceneTransitionFinished")]
    class FadeInOnSceneTransitionFinished: crate::GlobalNamespace::ZenjectSafeBehaviour, marker = UnityObject {
        fields {
            pub _fadeInOut: __il::Gc<crate::GlobalNamespace::FadeInOutController>,
            pub _gameScenesManager: __il::Gc<crate::GlobalNamespace::GameScenesManager>,
        }
        methods {
            inst fn FadeCoroutine() -> __il::Gc<crate::System::Collections::IEnumerator>;
            ctor fn New();
            inst fn OnDisable();
            virtual(4) fn OnEnablePostInjection();
            inst fn _ctor() = ".ctor";
        }
    }
}
