use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Tweening+Vector3Tween")]
cordl_type! {
    #[il2cpp("Tweening", "Vector3Tween", feature = "Tweening+Vector3Tween")]
    class Vector3Tween: crate::Tweening::Tween_1<crate::UnityEngine::Vector3> {
        methods {
            virtual(6) fn GetValue(t: f32) -> crate::UnityEngine::Vector3;
            ctor fn New_0();
            ctor fn New_Vector3_Vector3_Action_1_f32_AnimationCurve_f32_2(fromValue: crate::UnityEngine::Vector3, toValue: crate::UnityEngine::Vector3, onUpdate: __il::Gc<crate::System::Action_1<crate::UnityEngine::Vector3>>, duration: f32, animationCurve: __il::Gc<crate::UnityEngine::AnimationCurve>, delay: f32);
            ctor fn New_Vector3_Vector3_Action_1_f32_EaseType_f32_1(fromValue: crate::UnityEngine::Vector3, toValue: crate::UnityEngine::Vector3, onUpdate: __il::Gc<crate::System::Action_1<crate::UnityEngine::Vector3>>, duration: f32, easeType: crate::GlobalNamespace::EaseType, delay: f32);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Vector3_Vector3_Action_1_f32_AnimationCurve_f32_2(fromValue: crate::UnityEngine::Vector3, toValue: crate::UnityEngine::Vector3, onUpdate: __il::Gc<crate::System::Action_1<crate::UnityEngine::Vector3>>, duration: f32, animationCurve: __il::Gc<crate::UnityEngine::AnimationCurve>, delay: f32) = ".ctor";
            inst fn _ctor_Vector3_Vector3_Action_1_f32_EaseType_f32_1(fromValue: crate::UnityEngine::Vector3, toValue: crate::UnityEngine::Vector3, onUpdate: __il::Gc<crate::System::Action_1<crate::UnityEngine::Vector3>>, duration: f32, easeType: crate::GlobalNamespace::EaseType, delay: f32) = ".ctor";
        }
    }
}
