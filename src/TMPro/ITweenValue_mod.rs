use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+ITweenValue")]
cordl_type! {
    #[il2cpp("TMPro", "ITweenValue", feature = "TMPro+ITweenValue")]
    interface ITweenValue, contract = ITweenValue_Methods {
        methods {
            virtual(0) fn TweenValue(floatPercentage: f32);
            virtual(3) fn ValidTarget() -> bool;
            virtual(2) fn get_duration() -> f32;
            virtual(1) fn get_ignoreTimeScale() -> bool;
        }
    }
}
