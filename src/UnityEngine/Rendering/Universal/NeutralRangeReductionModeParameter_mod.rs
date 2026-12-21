use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+NeutralRangeReductionModeParameter")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "NeutralRangeReductionModeParameter", feature = "UnityEngine+Rendering+Universal+NeutralRangeReductionModeParameter")]
    class NeutralRangeReductionModeParameter: crate::UnityEngine::Rendering::VolumeParameter_1<crate::UnityEngine::Rendering::Universal::NeutralRangeReductionMode> {
        methods {
            ctor fn New(value: crate::UnityEngine::Rendering::Universal::NeutralRangeReductionMode, overrideState: bool);
            inst fn _ctor(value: crate::UnityEngine::Rendering::Universal::NeutralRangeReductionMode, overrideState: bool) = ".ctor";
        }
    }
}
