use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UnifiedRayTracing+RayTracingContext")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UnifiedRayTracing", "RayTracingContext", feature = "UnityEngine+Rendering+UnifiedRayTracing+RayTracingContext")]
    class RayTracingContext: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _Resources_k__BackingField: __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::RayTracingResources>,
            pub _BackendType_k__BackingField: crate::UnityEngine::Rendering::UnifiedRayTracing::RayTracingBackend,
            pub m_Backend: __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::IRayTracingBackend>,
            pub m_AccelStructCounter: __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::ReferenceCounter>,
            pub m_DispatchBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
        }
        methods {
            inst fn CreateAccelerationStructure(options: __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::AccelerationStructureOptions>) -> __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::IRayTracingAccelStruct>;
            inst fn CreateRayTracingShader(shader: __il::Gc<crate::UnityEngine::Object>) -> __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::IRayTracingShader>;
            inst fn Dispose();
            inst fn GetRequiredTraceScratchBufferSizeInBytes(width: u32, height: u32, depth: u32) -> u64;
            static fn GetScratchBufferStrideInBytes() -> u32;
            static fn IsBackendSupported(backend: crate::UnityEngine::Rendering::UnifiedRayTracing::RayTracingBackend) -> bool;
            inst fn LoadRayTracingShaderFromAssetBundle(assetBundle: __il::Gc<crate::UnityEngine::AssetBundle>, name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::IRayTracingShader>;
            ctor fn New_RayTracingBackend_RayTracingResources0(backend: crate::UnityEngine::Rendering::UnifiedRayTracing::RayTracingBackend, resources: __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::RayTracingResources>);
            ctor fn New_RayTracingResources1(resources: __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::RayTracingResources>);
            inst fn _ctor_RayTracingBackend_RayTracingResources0(backend: crate::UnityEngine::Rendering::UnifiedRayTracing::RayTracingBackend, resources: __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::RayTracingResources>) = ".ctor";
            inst fn _ctor_RayTracingResources1(resources: __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::RayTracingResources>) = ".ctor";
            inst fn get_BackendType() -> crate::UnityEngine::Rendering::UnifiedRayTracing::RayTracingBackend;
            inst fn get_Resources() -> __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::RayTracingResources>;
            inst fn set_BackendType(value: crate::UnityEngine::Rendering::UnifiedRayTracing::RayTracingBackend);
            inst fn set_Resources(value: __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::RayTracingResources>);
        }
    }
}
