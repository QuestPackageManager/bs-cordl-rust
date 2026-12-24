use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerScoreItem")]
cordl_type! {
    #[il2cpp("", "MultiplayerScoreItem", feature = "MultiplayerScoreItem")]
    class MultiplayerScoreItem: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _scoreText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _nameText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _tweeningManager: __il::Gc<crate::Tweening::TimeTweeningManager>,
            pub _nameColorTween: __il::Gc<crate::Tweening::Tween_1<crate::UnityEngine::Color>>,
            pub _scoreColorTween: __il::Gc<crate::Tweening::Tween_1<crate::UnityEngine::Color>>,
        }
        methods {
            inst fn AnimateColors(nameColor: crate::UnityEngine::Color, scoreColor: crate::UnityEngine::Color, duration: f32, easeType: crate::GlobalNamespace::EaseType);
            inst fn Awake();
            ctor fn New();
            inst fn OnDestroy();
            inst fn SetName(text: __il::Gc<__il::Il2CppString>);
            inst fn SetPositionAndRotation(position: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion);
            inst fn SetScore(text: __il::Gc<__il::Il2CppString>);
            inst fn _Awake_b__5_0(val: crate::UnityEngine::Color) = "<Awake>b__5_0";
            inst fn _Awake_b__5_1(val: crate::UnityEngine::Color) = "<Awake>b__5_1";
            inst fn _ctor() = ".ctor";
        }
    }
}
