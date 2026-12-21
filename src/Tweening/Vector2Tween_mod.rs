use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Tweening+Vector2Tween")]
cordl_type! {
    #[il2cpp("Tweening", "Vector2Tween", feature = "Tweening+Vector2Tween")]
    class Vector2Tween: crate::Tweening::Tween_1<crate::UnityEngine::Vector2> {
        methods {
            virtual(6) fn GetValue(t: f32) -> crate::UnityEngine::Vector2;
            ctor fn New_0();
            ctor fn New_Vector2_Vector2_Action_1_f32_AnimationCurve_f32_2(fromValue: crate::UnityEngine::Vector2, toValue: crate::UnityEngine::Vector2, onUpdate: __il::Gc<crate::System::Action_1<crate::UnityEngine::Vector2>>, duration: f32, animationCurve: __il::Gc<crate::UnityEngine::AnimationCurve>, delay: f32);
            ctor fn New_Vector2_Vector2_Action_1_f32_EaseType_f32_1(fromValue: crate::UnityEngine::Vector2, toValue: crate::UnityEngine::Vector2, onUpdate: __il::Gc<crate::System::Action_1<crate::UnityEngine::Vector2>>, duration: f32, easeType: crate::GlobalNamespace::EaseType, delay: f32);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Vector2_Vector2_Action_1_f32_AnimationCurve_f32_2(fromValue: crate::UnityEngine::Vector2, toValue: crate::UnityEngine::Vector2, onUpdate: __il::Gc<crate::System::Action_1<crate::UnityEngine::Vector2>>, duration: f32, animationCurve: __il::Gc<crate::UnityEngine::AnimationCurve>, delay: f32) = ".ctor";
            inst fn _ctor_Vector2_Vector2_Action_1_f32_EaseType_f32_1(fromValue: crate::UnityEngine::Vector2, toValue: crate::UnityEngine::Vector2, onUpdate: __il::Gc<crate::System::Action_1<crate::UnityEngine::Vector2>>, duration: f32, easeType: crate::GlobalNamespace::EaseType, delay: f32) = ".ctor";
        }
    }
}
