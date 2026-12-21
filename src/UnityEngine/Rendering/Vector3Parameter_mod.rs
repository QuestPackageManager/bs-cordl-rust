use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Vector3Parameter")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "Vector3Parameter", feature = "UnityEngine+Rendering+Vector3Parameter")]
    class Vector3Parameter: crate::UnityEngine::Rendering::VolumeParameter_1<crate::UnityEngine::Vector3> {
        methods {
            virtual(16) fn Interp(from: crate::UnityEngine::Vector3, to: crate::UnityEngine::Vector3, t: f32);
            ctor fn New(value: crate::UnityEngine::Vector3, overrideState: bool);
            inst fn _ctor(value: crate::UnityEngine::Vector3, overrideState: bool) = ".ctor";
        }
    }
}
