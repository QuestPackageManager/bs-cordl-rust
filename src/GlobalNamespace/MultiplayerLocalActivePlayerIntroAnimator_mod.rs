use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerLocalActivePlayerIntroAnimator")]
cordl_type! {
    #[il2cpp("", "MultiplayerLocalActivePlayerIntroAnimator", feature = "MultiplayerLocalActivePlayerIntroAnimator")]
    class MultiplayerLocalActivePlayerIntroAnimator: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _introPlayableDirector: __il::Gc<crate::UnityEngine::Playables::PlayableDirector>,
        }
        methods {
            ctor fn New();
            inst fn SetAfterIntroValues();
            inst fn SetBeforeIntroValues();
            inst fn _ctor() = ".ctor";
        }
    }
}
