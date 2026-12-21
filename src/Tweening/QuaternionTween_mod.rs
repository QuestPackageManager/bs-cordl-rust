use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Tweening+QuaternionTween")]
cordl_type! {
    #[il2cpp("Tweening", "QuaternionTween", feature = "Tweening+QuaternionTween")]
    class QuaternionTween: crate::Tweening::Tween_1<crate::UnityEngine::Quaternion> {
        methods {
            virtual(6) fn GetValue(t: f32) -> crate::UnityEngine::Quaternion;
            ctor fn New_0();
            ctor fn New_Quaternion_Quaternion_Action_1_f32_AnimationCurve_f32_2(fromValue: crate::UnityEngine::Quaternion, toValue: crate::UnityEngine::Quaternion, onUpdate: __il::Gc<crate::System::Action_1<crate::UnityEngine::Quaternion>>, duration: f32, animationCurve: __il::Gc<crate::UnityEngine::AnimationCurve>, delay: f32);
            ctor fn New_Quaternion_Quaternion_Action_1_f32_EaseType_f32_1(fromValue: crate::UnityEngine::Quaternion, toValue: crate::UnityEngine::Quaternion, onUpdate: __il::Gc<crate::System::Action_1<crate::UnityEngine::Quaternion>>, duration: f32, easeType: crate::GlobalNamespace::EaseType, delay: f32);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Quaternion_Quaternion_Action_1_f32_AnimationCurve_f32_2(fromValue: crate::UnityEngine::Quaternion, toValue: crate::UnityEngine::Quaternion, onUpdate: __il::Gc<crate::System::Action_1<crate::UnityEngine::Quaternion>>, duration: f32, animationCurve: __il::Gc<crate::UnityEngine::AnimationCurve>, delay: f32) = ".ctor";
            inst fn _ctor_Quaternion_Quaternion_Action_1_f32_EaseType_f32_1(fromValue: crate::UnityEngine::Quaternion, toValue: crate::UnityEngine::Quaternion, onUpdate: __il::Gc<crate::System::Action_1<crate::UnityEngine::Quaternion>>, duration: f32, easeType: crate::GlobalNamespace::EaseType, delay: f32) = ".ctor";
        }
    }
}
