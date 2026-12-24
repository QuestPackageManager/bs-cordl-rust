use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AudioLowPassFilter")]
cordl_type! {
    #[il2cpp("UnityEngine", "AudioLowPassFilter", feature = "UnityEngine+AudioLowPassFilter")]
    class AudioLowPassFilter: crate::UnityEngine::Behaviour, marker = UnityObject {
        methods {
            inst fn GetCustomLowpassLevelCurveCopy() -> __il::Gc<crate::UnityEngine::AnimationCurve>;
            static fn GetCustomLowpassLevelCurveCopy_Injected(_unity_self: crate::System::IntPtr) -> crate::System::IntPtr;
            ctor fn New();
            static fn SetCustomLowpassLevelCurveHelper(source: __il::Gc<crate::UnityEngine::AudioLowPassFilter>, curve: __il::Gc<crate::UnityEngine::AnimationCurve>);
            static fn SetCustomLowpassLevelCurveHelper_Injected(source: crate::System::IntPtr, curve: crate::System::IntPtr);
            inst fn _ctor() = ".ctor";
            inst fn get_customCutoffCurve() -> __il::Gc<crate::UnityEngine::AnimationCurve>;
            inst fn get_cutoffFrequency() -> f32;
            static fn get_cutoffFrequency_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_lowpassResonanceQ() -> f32;
            static fn get_lowpassResonanceQ_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn set_customCutoffCurve(value: __il::Gc<crate::UnityEngine::AnimationCurve>);
            inst fn set_cutoffFrequency(value: f32);
            static fn set_cutoffFrequency_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_lowpassResonanceQ(value: f32);
            static fn set_lowpassResonanceQ_Injected(_unity_self: crate::System::IntPtr, value: f32);
        }
    }
}
