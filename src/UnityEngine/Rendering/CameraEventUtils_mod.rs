use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+CameraEventUtils")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "CameraEventUtils", feature = "UnityEngine+Rendering+CameraEventUtils")]
    class CameraEventUtils: __il::Il2CppObject {
        methods {
            static fn IsValid(value: crate::UnityEngine::Rendering::CameraEvent) -> bool;
        }
    }
}
