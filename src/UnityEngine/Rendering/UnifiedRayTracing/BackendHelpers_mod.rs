use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UnifiedRayTracing+BackendHelpers")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UnifiedRayTracing", "BackendHelpers", feature = "UnityEngine+Rendering+UnifiedRayTracing+BackendHelpers")]
    class BackendHelpers: __il::Il2CppObject {
        methods {
            static fn GetFileNameOfShader(backend: crate::UnityEngine::Rendering::UnifiedRayTracing::RayTracingBackend, fileName: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn GetTypeOfShader(backend: crate::UnityEngine::Rendering::UnifiedRayTracing::RayTracingBackend) -> __il::Gc<crate::System::Type>;
        }
    }
}
