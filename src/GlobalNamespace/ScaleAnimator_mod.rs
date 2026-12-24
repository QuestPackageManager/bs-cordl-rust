use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ScaleAnimator")]
cordl_type! {
    #[il2cpp("", "ScaleAnimator", feature = "ScaleAnimator")]
    class ScaleAnimator: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _displayedScale: f32,
            pub _targetTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _tweeningManager: __il::Gc<crate::Tweening::TimeTweeningManager>,
            pub _scaleUpTween: __il::Gc<crate::Tweening::Tween_1<f32>>,
            pub _scaleDownTween: __il::Gc<crate::Tweening::Tween_1<f32>>,
            pub _initialized: bool,
        }
        methods {
            inst fn Animate(show: bool, duration: f32, easeType: crate::GlobalNamespace::EaseType, delay: f32);
            inst fn HideInstant();
            inst fn InitIfNeeded();
            ctor fn New();
            inst fn OnDestroy();
            inst fn SetPositionAndRotation(position: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion);
            inst fn ShowInstant();
            inst fn _InitIfNeeded_b__7_0(val: f32) = "<InitIfNeeded>b__7_0";
            inst fn _InitIfNeeded_b__7_1(val: f32) = "<InitIfNeeded>b__7_1";
            inst fn _InitIfNeeded_b__7_2() = "<InitIfNeeded>b__7_2";
            inst fn _InitIfNeeded_b__7_3() = "<InitIfNeeded>b__7_3";
            inst fn _ctor() = ".ctor";
        }
    }
}
