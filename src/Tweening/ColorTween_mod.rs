use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Tweening+ColorTween")]
cordl_type! {
    #[il2cpp("Tweening", "ColorTween", feature = "Tweening+ColorTween")]
    class ColorTween: crate::Tweening::Tween_1<crate::UnityEngine::Color> {
        methods {
            virtual(6) fn GetValue(t: f32) -> crate::UnityEngine::Color;
            ctor fn New_0();
            ctor fn New_Color_Color_Action_1_f32_AnimationCurve_f32_2(fromValue: crate::UnityEngine::Color, toValue: crate::UnityEngine::Color, onUpdate: __il::Gc<crate::System::Action_1<crate::UnityEngine::Color>>, duration: f32, animationCurve: __il::Gc<crate::UnityEngine::AnimationCurve>, delay: f32);
            ctor fn New_Color_Color_Action_1_f32_EaseType_f32_1(fromValue: crate::UnityEngine::Color, toValue: crate::UnityEngine::Color, onUpdate: __il::Gc<crate::System::Action_1<crate::UnityEngine::Color>>, duration: f32, easeType: crate::GlobalNamespace::EaseType, delay: f32);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Color_Color_Action_1_f32_AnimationCurve_f32_2(fromValue: crate::UnityEngine::Color, toValue: crate::UnityEngine::Color, onUpdate: __il::Gc<crate::System::Action_1<crate::UnityEngine::Color>>, duration: f32, animationCurve: __il::Gc<crate::UnityEngine::AnimationCurve>, delay: f32) = ".ctor";
            inst fn _ctor_Color_Color_Action_1_f32_EaseType_f32_1(fromValue: crate::UnityEngine::Color, toValue: crate::UnityEngine::Color, onUpdate: __il::Gc<crate::System::Action_1<crate::UnityEngine::Color>>, duration: f32, easeType: crate::GlobalNamespace::EaseType, delay: f32) = ".ctor";
        }
    }
}
