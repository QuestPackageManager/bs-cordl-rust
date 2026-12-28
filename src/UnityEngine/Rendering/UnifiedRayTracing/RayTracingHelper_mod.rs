use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UnifiedRayTracing+RayTracingHelper")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UnifiedRayTracing", "RayTracingHelper", feature = "UnityEngine+Rendering+UnifiedRayTracing+RayTracingHelper")]
    class RayTracingHelper: __il::Il2CppObject {
        consts {
            ScratchBufferTarget: crate::UnityEngine::GraphicsBuffer_Target = <crate::UnityEngine::GraphicsBuffer_Target>::Structured;
        }
        methods {
            static fn CreateDispatchIndirectBuffer() -> __il::Gc<crate::UnityEngine::GraphicsBuffer>;
            static fn CreateScratchBufferForBuild(accelStruct: __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::IRayTracingAccelStruct>) -> __il::Gc<crate::UnityEngine::GraphicsBuffer>;
            static fn CreateScratchBufferForBuildAndDispatch(accelStruct: __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::IRayTracingAccelStruct>, shader: __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::IRayTracingShader>, dispatchWidth: u32, dispatchHeight: u32, dispatchDepth: u32) -> __il::Gc<crate::UnityEngine::GraphicsBuffer>;
            static fn CreateScratchBufferForTrace(shader: __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::IRayTracingShader>, dispatchWidth: u32, dispatchHeight: u32, dispatchDepth: u32) -> __il::Gc<crate::UnityEngine::GraphicsBuffer>;
            static fn ResizeScratchBufferForBuild(accelStruct: __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::IRayTracingAccelStruct>, scratchBuffer: __il::ByRefMut<__il::Gc<crate::UnityEngine::GraphicsBuffer>>);
            static fn ResizeScratchBufferForTrace(shader: __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::IRayTracingShader>, dispatchWidth: u32, dispatchHeight: u32, dispatchDepth: u32, scratchBuffer: __il::ByRefMut<__il::Gc<crate::UnityEngine::GraphicsBuffer>>);
        }
    }
}
