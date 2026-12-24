use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerCenterTextAnimator")]
cordl_type! {
    #[il2cpp("", "MultiplayerCenterTextAnimator", feature = "MultiplayerCenterTextAnimator")]
    class MultiplayerCenterTextAnimator: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _text: __il::Gc<crate::TMPro::TextMeshPro>,
            pub _scalingTarget: __il::Gc<crate::UnityEngine::Transform>,
            pub _tweeningManager: __il::Gc<crate::Tweening::TimeTweeningManager>,
            pub _fadeInTween: __il::Gc<crate::Tweening::Tween_1<f32>>,
            pub _fadeOutTween: __il::Gc<crate::Tweening::Tween_1<f32>>,
            pub _fontSizeTween: __il::Gc<crate::Tweening::Tween_1<f32>>,
            pub _colorTween: __il::Gc<crate::Tweening::Tween_1<crate::UnityEngine::Color>>,
            pub _offsetTween: __il::Gc<crate::Tweening::Tween_1<crate::UnityEngine::Vector3>>,
        }
        methods {
            inst fn AnimateEnabled(isEnabled: bool, duration: f32, easeType: crate::GlobalNamespace::EaseType);
            inst fn AnimateFontSize(fontSize: f32, duration: f32, easeType: crate::GlobalNamespace::EaseType);
            inst fn AnimatePositionOffsetSize(offset: crate::UnityEngine::Vector3, duration: f32, easeType: crate::GlobalNamespace::EaseType);
            inst fn AnimateTextColor(color: crate::UnityEngine::Color, duration: f32, easeType: crate::GlobalNamespace::EaseType);
            inst fn Awake();
            ctor fn New();
            inst fn OnDestroy();
            inst fn SetText(text: __il::Gc<__il::Il2CppString>);
            inst fn _Awake_b__8_0(val: f32) = "<Awake>b__8_0";
            inst fn _Awake_b__8_1(val: f32) = "<Awake>b__8_1";
            inst fn _Awake_b__8_2(val: f32) = "<Awake>b__8_2";
            inst fn _Awake_b__8_3(val: crate::UnityEngine::Color) = "<Awake>b__8_3";
            inst fn _Awake_b__8_4(val: crate::UnityEngine::Vector3) = "<Awake>b__8_4";
            inst fn _Awake_b__8_5() = "<Awake>b__8_5";
            inst fn _ctor() = ".ctor";
        }
    }
}
