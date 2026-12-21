use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+XRSystemUniversal")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "XRSystemUniversal", feature = "UnityEngine+Rendering+Universal+XRSystemUniversal")]
    class XRSystemUniversal: __il::Il2CppObject {
        methods {
            static fn BeginLateLatching(camera: __il::Gc<crate::UnityEngine::Camera>, xrPass: __il::Gc<crate::UnityEngine::Rendering::Universal::XRPassUniversal>);
            static fn EndLateLatching(camera: __il::Gc<crate::UnityEngine::Camera>, xrPass: __il::Gc<crate::UnityEngine::Rendering::Universal::XRPassUniversal>);
            static fn GetMaterialPropertyBlock() -> __il::Gc<crate::UnityEngine::MaterialPropertyBlock>;
            static fn MarkShaderProperties(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, xrPass: __il::Gc<crate::UnityEngine::Rendering::Universal::XRPassUniversal>, renderIntoTexture: bool);
            static fn UnmarkShaderProperties(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, xrPass: __il::Gc<crate::UnityEngine::Rendering::Universal::XRPassUniversal>);
        }
    }
}
