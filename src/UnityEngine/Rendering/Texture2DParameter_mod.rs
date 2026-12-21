use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Texture2DParameter")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "Texture2DParameter", feature = "UnityEngine+Rendering+Texture2DParameter")]
    class Texture2DParameter: crate::UnityEngine::Rendering::VolumeParameter_1<__il::Gc<crate::UnityEngine::Texture>> {
        methods {
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New(value: __il::Gc<crate::UnityEngine::Texture>, overrideState: bool);
            inst fn _ctor(value: __il::Gc<crate::UnityEngine::Texture>, overrideState: bool) = ".ctor";
        }
    }
}
