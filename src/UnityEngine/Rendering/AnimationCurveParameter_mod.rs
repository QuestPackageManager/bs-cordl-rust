use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+AnimationCurveParameter")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "AnimationCurveParameter", feature = "UnityEngine+Rendering+AnimationCurveParameter")]
    class AnimationCurveParameter: crate::UnityEngine::Rendering::VolumeParameter_1<__il::Gc<crate::UnityEngine::AnimationCurve>> {
        methods {
            virtual(12) fn Clone() -> __il::Gc<__il::Il2CppObject>;
            virtual(2) fn GetHashCode() -> i32;
            virtual(16) fn Interp(lhsCurve: __il::Gc<crate::UnityEngine::AnimationCurve>, rhsCurve: __il::Gc<crate::UnityEngine::AnimationCurve>, t: f32);
            ctor fn New(value: __il::Gc<crate::UnityEngine::AnimationCurve>, overrideState: bool);
            virtual(8) fn SetValue(parameter: __il::Gc<crate::UnityEngine::Rendering::VolumeParameter>);
            inst fn _ctor(value: __il::Gc<crate::UnityEngine::AnimationCurve>, overrideState: bool) = ".ctor";
        }
    }
}
