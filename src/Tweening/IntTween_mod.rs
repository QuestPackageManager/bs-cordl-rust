use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Tweening+IntTween")]
cordl_type! {
    #[il2cpp("Tweening", "IntTween", feature = "Tweening+IntTween")]
    class IntTween: crate::Tweening::Tween_1<i32> {
        fields {
            pub _roundingType: crate::Tweening::IntTween_RoundingType,
        }
        types {
            #[cfg(feature = "Tweening+IntTween+RoundingType")]
            pub RoundingType = crate::Tweening::IntTween_RoundingType;
        }
        methods {
            virtual(6) fn GetValue(t: f32) -> i32;
            ctor fn New_0();
            ctor fn New_i32_i32_Action_1_f32_AnimationCurve_IntTween_RoundingType_f32_2(fromValue: i32, toValue: i32, onUpdate: __il::Gc<crate::System::Action_1<i32>>, duration: f32, animationCurve: __il::Gc<crate::UnityEngine::AnimationCurve>, roundingType: crate::Tweening::IntTween_RoundingType, delay: f32);
            ctor fn New_i32_i32_Action_1_f32_EaseType_IntTween_RoundingType_f32_1(fromValue: i32, toValue: i32, onUpdate: __il::Gc<crate::System::Action_1<i32>>, duration: f32, easeType: crate::GlobalNamespace::EaseType, roundingType: crate::Tweening::IntTween_RoundingType, delay: f32);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_i32_i32_Action_1_f32_AnimationCurve_IntTween_RoundingType_f32_2(fromValue: i32, toValue: i32, onUpdate: __il::Gc<crate::System::Action_1<i32>>, duration: f32, animationCurve: __il::Gc<crate::UnityEngine::AnimationCurve>, roundingType: crate::Tweening::IntTween_RoundingType, delay: f32) = ".ctor";
            inst fn _ctor_i32_i32_Action_1_f32_EaseType_IntTween_RoundingType_f32_1(fromValue: i32, toValue: i32, onUpdate: __il::Gc<crate::System::Action_1<i32>>, duration: f32, easeType: crate::GlobalNamespace::EaseType, roundingType: crate::Tweening::IntTween_RoundingType, delay: f32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Tweening+IntTween+RoundingType")]
cordl_type! {
    #[il2cpp("Tweening", "IntTween/RoundingType")]
    enum IntTween_RoundingType: i32 {
        Ceil = 2i32,
        Floor = 0i32,
        Round = 1i32,
    }
}
