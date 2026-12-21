use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Experimental+Easing")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Experimental", "Easing", feature = "UnityEngine+UIElements+Experimental+Easing")]
    class Easing: __il::Il2CppObject {
        methods {
            static fn InBack(t: f32) -> f32;
            static fn InBounce(t: f32) -> f32;
            static fn InCirc(t: f32) -> f32;
            static fn InCubic(t: f32) -> f32;
            static fn InElastic(t: f32) -> f32;
            static fn InOutBack(t: f32) -> f32;
            static fn InOutBounce(t: f32) -> f32;
            static fn InOutCirc(t: f32) -> f32;
            static fn InOutCubic(t: f32) -> f32;
            static fn InOutElastic(t: f32) -> f32;
            static fn InOutPower(t: f32, power: i32) -> f32;
            static fn InOutQuad(t: f32) -> f32;
            static fn InOutSine(t: f32) -> f32;
            static fn InPower(t: f32, power: i32) -> f32;
            static fn InQuad(t: f32) -> f32;
            static fn InSine(t: f32) -> f32;
            static fn Linear(t: f32) -> f32;
            static fn OutBack(t: f32) -> f32;
            static fn OutBounce(t: f32) -> f32;
            static fn OutCirc(t: f32) -> f32;
            static fn OutCubic(t: f32) -> f32;
            static fn OutElastic(t: f32) -> f32;
            static fn OutPower(t: f32, power: i32) -> f32;
            static fn OutQuad(t: f32) -> f32;
            static fn OutSine(t: f32) -> f32;
        }
    }
}
