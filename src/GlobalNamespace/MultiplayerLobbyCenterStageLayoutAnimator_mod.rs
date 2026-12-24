use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerLobbyCenterStageLayoutAnimator")]
cordl_type! {
    #[il2cpp("", "MultiplayerLobbyCenterStageLayoutAnimator", feature = "MultiplayerLobbyCenterStageLayoutAnimator")]
    class MultiplayerLobbyCenterStageLayoutAnimator: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _nextLevelTransform: __il::Gc<crate::UnityEngine::RectTransform>,
            pub _nextLevelBasePosition: __il::Gc<crate::UnityEngine::RectTransform>,
            pub _nextLevelCountdownPosition: __il::Gc<crate::UnityEngine::RectTransform>,
            pub _transitionDuration: f32,
            pub _tweeningManager: __il::Gc<crate::Tweening::TimeTweeningManager>,
        }
        methods {
            inst fn Move(from: crate::UnityEngine::Vector3, to: crate::UnityEngine::Vector3, duration: f32);
            ctor fn New();
            inst fn StartCountdown();
            inst fn StopCountdown(instant: bool);
            inst fn _Move_b__7_0(pos: crate::UnityEngine::Vector3) = "<Move>b__7_0";
            inst fn _ctor() = ".ctor";
        }
    }
}
