use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ProbeTouchupVolume")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeTouchupVolume", feature = "UnityEngine+Rendering+ProbeTouchupVolume")]
    class ProbeTouchupVolume: crate::UnityEngine::Rendering::ProbeAdjustmentVolume, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
