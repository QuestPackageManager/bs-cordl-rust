use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+APVLeakReductionModeParameter")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "APVLeakReductionModeParameter", feature = "UnityEngine+Rendering+APVLeakReductionModeParameter")]
    class APVLeakReductionModeParameter: crate::UnityEngine::Rendering::VolumeParameter_1<crate::UnityEngine::Rendering::APVLeakReductionMode> {
        methods {
            ctor fn New(value: crate::UnityEngine::Rendering::APVLeakReductionMode, overrideState: bool);
            inst fn _ctor(value: crate::UnityEngine::Rendering::APVLeakReductionMode, overrideState: bool) = ".ctor";
        }
    }
}
