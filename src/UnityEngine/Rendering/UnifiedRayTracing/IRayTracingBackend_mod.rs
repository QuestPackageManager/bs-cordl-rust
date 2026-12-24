use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UnifiedRayTracing+IRayTracingBackend")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UnifiedRayTracing", "IRayTracingBackend", feature = "UnityEngine+Rendering+UnifiedRayTracing+IRayTracingBackend")]
    interface IRayTracingBackend, contract = IRayTracingBackend_Methods {
        methods {
            virtual(1) fn CreateAccelerationStructure(options: __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::AccelerationStructureOptions>, counter: __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::ReferenceCounter>) -> __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::IRayTracingAccelStruct>;
            virtual(0) fn CreateRayTracingShader(shader: __il::Gc<crate::UnityEngine::Object>, kernelName: __il::Gc<__il::Il2CppString>, dispatchBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>) -> __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::IRayTracingShader>;
            virtual(2) fn GetRequiredTraceScratchBufferSizeInBytes(width: u32, height: u32, depth: u32) -> u64;
        }
    }
}
