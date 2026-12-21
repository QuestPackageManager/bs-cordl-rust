use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+LightExtensions")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "LightExtensions", feature = "UnityEngine+Rendering+Universal+LightExtensions")]
    class LightExtensions: __il::Il2CppObject {
        methods {
            static fn GetUniversalAdditionalLightData(light: __il::Gc<crate::UnityEngine::Light>) -> __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalAdditionalLightData>;
        }
    }
}
