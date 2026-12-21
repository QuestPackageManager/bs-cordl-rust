use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UnifiedRayTracing+HardwareRayTracingBackend")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UnifiedRayTracing", "HardwareRayTracingBackend", feature = "UnityEngine+Rendering+UnifiedRayTracing+HardwareRayTracingBackend")]
    class HardwareRayTracingBackend: __il::Il2CppObject {
        implements {
            crate::UnityEngine::Rendering::UnifiedRayTracing::IRayTracingBackend,
        }
        fields {
            pub m_Resources: __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::RayTracingResources>,
        }
        methods {
            inst fn CreateAccelerationStructure(options: __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::AccelerationStructureOptions>, counter: __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::ReferenceCounter>) -> __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::IRayTracingAccelStruct>;
            inst fn CreateRayTracingShader(shader: __il::Gc<crate::UnityEngine::Object>, kernelName: __il::Gc<__il::Il2CppString>, dispatchBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>) -> __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::IRayTracingShader>;
            inst fn GetRequiredTraceScratchBufferSizeInBytes(width: u32, height: u32, depth: u32) -> u64;
            ctor fn New(resources: __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::RayTracingResources>);
            inst fn _ctor(resources: __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::RayTracingResources>) = ".ctor";
        }
    }
}
