use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UI+CoroutineTween+ITweenValue")]
cordl_type! {
    #[il2cpp("UnityEngine.UI.CoroutineTween", "ITweenValue", feature = "UnityEngine+UI+CoroutineTween+ITweenValue")]
    interface ITweenValue, contract = ITweenValue_Methods {
        methods {
            virtual(0) fn TweenValue(floatPercentage: f32);
            virtual(3) fn ValidTarget() -> bool;
            virtual(2) fn get_duration() -> f32;
            virtual(1) fn get_ignoreTimeScale() -> bool;
        }
    }
}
