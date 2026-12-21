use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+UnifiedRayTracing+HardwareRayTracingAccelStruct"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UnifiedRayTracing", "HardwareRayTracingAccelStruct", feature = "UnityEngine+Rendering+UnifiedRayTracing+HardwareRayTracingAccelStruct")]
    class HardwareRayTracingAccelStruct: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
            crate::UnityEngine::Rendering::UnifiedRayTracing::IRayTracingAccelStruct,
        }
        fields {
            pub _accelStruct_k__BackingField: __il::Gc<crate::UnityEngine::Rendering::RayTracingAccelerationStructure>,
            pub m_BuildFlags: crate::UnityEngine::Rendering::RayTracingAccelerationStructureBuildFlags,
            pub m_Meshes: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<crate::UnityEngine::Mesh>>>,
            pub m_Counter: __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::ReferenceCounter>,
        }
        methods {
            inst fn AddInstance(meshInstance: crate::UnityEngine::Rendering::UnifiedRayTracing::MeshInstanceDesc) -> i32;
            inst fn Build(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, scratchBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>);
            inst fn CheckInstanceHandleIsValid(instanceHandle: i32);
            inst fn ClearInstances();
            inst fn Dispose();
            inst fn GetBuildScratchBufferRequiredSizeInBytes() -> u64;
            ctor fn New(options: __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::AccelerationStructureOptions>, counter: __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::ReferenceCounter>);
            inst fn RemoveInstance(instanceHandle: i32);
            inst fn UpdateInstanceID(instanceHandle: i32, instanceID: u32);
            inst fn UpdateInstanceMask(instanceHandle: i32, mask: u32);
            inst fn UpdateInstanceTransform(instanceHandle: i32, localToWorldMatrix: crate::UnityEngine::Matrix4x4);
            inst fn _ctor(options: __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::AccelerationStructureOptions>, counter: __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::ReferenceCounter>) = ".ctor";
            inst fn get_accelStruct() -> __il::Gc<crate::UnityEngine::Rendering::RayTracingAccelerationStructure>;
        }
    }
}
