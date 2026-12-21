use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+NoInterpVector3Parameter")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "NoInterpVector3Parameter", feature = "UnityEngine+Rendering+NoInterpVector3Parameter")]
    class NoInterpVector3Parameter: crate::UnityEngine::Rendering::VolumeParameter_1<crate::UnityEngine::Vector3> {
        methods {
            ctor fn New(value: crate::UnityEngine::Vector3, overrideState: bool);
            inst fn _ctor(value: crate::UnityEngine::Vector3, overrideState: bool) = ".ctor";
        }
    }
}
