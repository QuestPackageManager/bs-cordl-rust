use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerConnectedPlayerIntroAnimator")]
cordl_type! {
    #[il2cpp("", "MultiplayerConnectedPlayerIntroAnimator", feature = "MultiplayerConnectedPlayerIntroAnimator")]
    class MultiplayerConnectedPlayerIntroAnimator: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _introPlayableDirector: __il::Gc<crate::UnityEngine::Playables::PlayableDirector>,
        }
        methods {
            ctor fn New();
            inst fn SetBeforeIntroValues();
            inst fn _ctor() = ".ctor";
        }
    }
}
