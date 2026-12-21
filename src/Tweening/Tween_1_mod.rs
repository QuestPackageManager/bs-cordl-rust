use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Tweening+Tween_1")]
cordl_type! {
    #[il2cpp("Tweening", "Tween`1", feature = "Tweening+Tween_1")]
    class Tween_1<T>: crate::Tweening::Tween {
        fields {
            pub fromValue: T,
            pub toValue: T,
            pub onUpdate: __il::Gc<crate::System::Action_1<T>>,
        }
        methods {
            inst fn ForceOnUpdate();
            virtual(6) fn GetValue(t: f32) -> T;
            inst fn Init(fromValue: T, toValue: T, onUpdate: __il::Gc<crate::System::Action_1<T>>, duration: f32, easeType: crate::GlobalNamespace::EaseType, delay: f32);
            ctor fn New_0();
            ctor fn New_T_T_Action_1_f32_AnimationCurve_f32_2(fromValue: T, toValue: T, onUpdate: __il::Gc<crate::System::Action_1<T>>, duration: f32, animationCurve: __il::Gc<crate::UnityEngine::AnimationCurve>, delay: f32);
            ctor fn New_T_T_Action_1_f32_EaseType_f32_1(fromValue: T, toValue: T, onUpdate: __il::Gc<crate::System::Action_1<T>>, duration: f32, easeType: crate::GlobalNamespace::EaseType, delay: f32);
            static fn OnDespawned(t: __il::Gc<crate::Tweening::Tween_1<T>>);
            static fn OnSpawned(fromValue: T, toValue: T, onUpdate: __il::Gc<crate::System::Action_1<T>>, duration: f32, easeType: crate::GlobalNamespace::EaseType, delay: f32, t: __il::Gc<crate::Tweening::Tween_1<T>>);
            virtual(5) fn Sample(t: f32);
            virtual(4) fn Update(currentTime: f32);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_T_T_Action_1_f32_AnimationCurve_f32_2(fromValue: T, toValue: T, onUpdate: __il::Gc<crate::System::Action_1<T>>, duration: f32, animationCurve: __il::Gc<crate::UnityEngine::AnimationCurve>, delay: f32) = ".ctor";
            inst fn _ctor_T_T_Action_1_f32_EaseType_f32_1(fromValue: T, toValue: T, onUpdate: __il::Gc<crate::System::Action_1<T>>, duration: f32, easeType: crate::GlobalNamespace::EaseType, delay: f32) = ".ctor";
        }
    }
}
