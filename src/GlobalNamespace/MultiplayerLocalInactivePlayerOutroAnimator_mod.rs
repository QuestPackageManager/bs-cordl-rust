use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerLocalInactivePlayerOutroAnimator")]
cordl_type! {
    #[il2cpp("", "MultiplayerLocalInactivePlayerOutroAnimator", feature = "MultiplayerLocalInactivePlayerOutroAnimator")]
    class MultiplayerLocalInactivePlayerOutroAnimator: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _outroPlayableDirector: __il::Gc<crate::UnityEngine::Playables::PlayableDirector>,
            pub _multiplayerController: __il::Gc<crate::GlobalNamespace::MultiplayerController>,
        }
        methods {
            ctor fn New();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
