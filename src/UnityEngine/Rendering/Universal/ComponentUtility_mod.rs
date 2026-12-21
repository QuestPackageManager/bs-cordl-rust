use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+ComponentUtility")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ComponentUtility", feature = "UnityEngine+Rendering+Universal+ComponentUtility")]
    class ComponentUtility: __il::Il2CppObject {
        methods {
            static fn IsUniversalCamera(camera: __il::Gc<crate::UnityEngine::Camera>) -> bool;
            static fn IsUniversalLight(light: __il::Gc<crate::UnityEngine::Light>) -> bool;
        }
    }
}
