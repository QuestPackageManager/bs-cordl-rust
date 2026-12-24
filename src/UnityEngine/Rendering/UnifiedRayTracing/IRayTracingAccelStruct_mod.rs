use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UnifiedRayTracing+IRayTracingAccelStruct")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UnifiedRayTracing", "IRayTracingAccelStruct", feature = "UnityEngine+Rendering+UnifiedRayTracing+IRayTracingAccelStruct")]
    interface IRayTracingAccelStruct, contract = IRayTracingAccelStruct_Methods {
        implements {
            crate::System::IDisposable,
        }
        methods {
            virtual(0) fn AddInstance(meshInstance: crate::UnityEngine::Rendering::UnifiedRayTracing::MeshInstanceDesc) -> i32;
            virtual(6) fn Build(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, scratchBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>);
            virtual(2) fn ClearInstances();
            virtual(7) fn GetBuildScratchBufferRequiredSizeInBytes() -> u64;
            virtual(1) fn RemoveInstance(instanceHandle: i32);
            virtual(4) fn UpdateInstanceID(instanceHandle: i32, instanceID: u32);
            virtual(5) fn UpdateInstanceMask(instanceHandle: i32, mask: u32);
            virtual(3) fn UpdateInstanceTransform(instanceHandle: i32, localToWorldMatrix: crate::UnityEngine::Matrix4x4);
        }
    }
}
