use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+NoInterpCubemapParameter")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "NoInterpCubemapParameter", feature = "UnityEngine+Rendering+NoInterpCubemapParameter")]
    class NoInterpCubemapParameter: crate::UnityEngine::Rendering::VolumeParameter_1<__il::Gc<crate::UnityEngine::Cubemap>> {
        methods {
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New(value: __il::Gc<crate::UnityEngine::Cubemap>, overrideState: bool);
            inst fn _ctor(value: __il::Gc<crate::UnityEngine::Cubemap>, overrideState: bool) = ".ctor";
        }
    }
}
