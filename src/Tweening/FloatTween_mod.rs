use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Tweening+FloatTween")]
cordl_type! {
    #[il2cpp("Tweening", "FloatTween", feature = "Tweening+FloatTween")]
    class FloatTween: crate::Tweening::Tween_1<f32> {
        methods {
            virtual(6) fn GetValue(t: f32) -> f32;
            ctor fn New_0();
            ctor fn New_f32_f32_Action_1_f32_AnimationCurve_f32_2(fromValue: f32, toValue: f32, onUpdate: __il::Gc<crate::System::Action_1<f32>>, duration: f32, animationCurve: __il::Gc<crate::UnityEngine::AnimationCurve>, delay: f32);
            ctor fn New_f32_f32_Action_1_f32_EaseType_f32_1(fromValue: f32, toValue: f32, onUpdate: __il::Gc<crate::System::Action_1<f32>>, duration: f32, easeType: crate::GlobalNamespace::EaseType, delay: f32);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_f32_f32_Action_1_f32_AnimationCurve_f32_2(fromValue: f32, toValue: f32, onUpdate: __il::Gc<crate::System::Action_1<f32>>, duration: f32, animationCurve: __il::Gc<crate::UnityEngine::AnimationCurve>, delay: f32) = ".ctor";
            inst fn _ctor_f32_f32_Action_1_f32_EaseType_f32_1(fromValue: f32, toValue: f32, onUpdate: __il::Gc<crate::System::Action_1<f32>>, duration: f32, easeType: crate::GlobalNamespace::EaseType, delay: f32) = ".ctor";
        }
    }
}
