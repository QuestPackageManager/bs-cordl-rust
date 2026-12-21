use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FixedUpdateVector3SmoothValue")]
cordl_type! {
    #[il2cpp("", "FixedUpdateVector3SmoothValue", feature = "FixedUpdateVector3SmoothValue")]
    class FixedUpdateVector3SmoothValue: crate::GlobalNamespace::FixedUpdateSmoothValue_1<crate::UnityEngine::Vector3> {
        methods {
            virtual(4) fn Interpolate(value0: crate::UnityEngine::Vector3, value1: crate::UnityEngine::Vector3, t: f32) -> crate::UnityEngine::Vector3;
            ctor fn New(smooth: f32);
            inst fn _ctor(smooth: f32) = ".ctor";
        }
    }
}
