use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UnifiedRayTracing+AccelStructInstances")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UnifiedRayTracing", "AccelStructInstances", feature = "UnityEngine+Rendering+UnifiedRayTracing+AccelStructInstances")]
    class AccelStructInstances: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_GeometryPool: __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::GeometryPool>,
            pub m_InstanceBuffer: __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::PersistentGpuArray_1<crate::UnityEngine::Rendering::UnifiedRayTracing::AccelStructInstances_RTInstance>>,
            pub m_Instances: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::AccelStructInstances_InstanceEntry>>>,
            pub m_FrameTimestamp: u32,
            pub m_TransformTouchedLastTimestamp: u32,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+UnifiedRayTracing+AccelStructInstances+InstanceEntry")]
            pub InstanceEntry = crate::UnityEngine::Rendering::UnifiedRayTracing::AccelStructInstances_InstanceEntry;
            #[cfg(feature = "UnityEngine+Rendering+UnifiedRayTracing+AccelStructInstances+RTInstance")]
            pub RTInstance = crate::UnityEngine::Rendering::UnifiedRayTracing::AccelStructInstances_RTInstance;
        }
        methods {
            inst fn AddInstance_BlockAllocator_Allocation_ByRef_u32_1(slotAllocation: crate::UnityEngine::Rendering::UnifiedRayTracing::BlockAllocator_Allocation, meshInstance: __il::ByRef<crate::UnityEngine::Rendering::UnifiedRayTracing::MeshInstanceDesc>, materialID: u32, renderingLayerMask: u32) = "AddInstance";
            inst fn AddInstance_MeshInstanceDesc_u32_0(meshInstance: crate::UnityEngine::Rendering::UnifiedRayTracing::MeshInstanceDesc, materialID: u32, renderingLayerMask: u32) -> i32 = "AddInstance";
            inst fn AddInstances(meshInstances: crate::System::Span_1<crate::UnityEngine::Rendering::UnifiedRayTracing::MeshInstanceDesc>, materialIDs: crate::System::Span_1<u32>, renderingLayerMask: crate::System::Span_1<u32>) -> i32;
            inst fn Bind(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, shader: __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::IRayTracingShader>);
            inst fn ClearInstances();
            inst fn Dispose();
            inst fn GetEntryGeomAllocation(handle: crate::UnityEngine::Rendering::UnifiedRayTracing::GeometryPoolHandle, submeshIndex: i32) -> crate::UnityEngine::Rendering::UnifiedRayTracing::GeometryPool_MeshChunk;
            inst fn GetInstanceCount() -> i32;
            ctor fn New(geometryPool: __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::GeometryPool>);
            inst fn NextFrame();
            static fn NormalMatrix(m: crate::Unity::Mathematics::float4x4) -> crate::Unity::Mathematics::float4x4;
            inst fn RemoveInstance(instanceHandle: i32);
            inst fn UpdateInstanceMask(instanceHandle: i32, mask: u32);
            inst fn UpdateInstanceMaterialID(instanceHandle: i32, materialID: u32);
            inst fn UpdateInstanceTransform(instanceHandle: i32, localToWorldMatrix: crate::UnityEngine::Matrix4x4);
            inst fn UpdateRenderingLayerMask(instanceHandle: i32, renderingLayerMask: u32);
            inst fn _ctor(geometryPool: __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::GeometryPool>) = ".ctor";
            inst fn get_geometryPool() -> __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::GeometryPool>;
            inst fn get_indexBuffer() -> __il::Gc<crate::UnityEngine::GraphicsBuffer>;
            inst fn get_instanceBuffer() -> __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::PersistentGpuArray_1<crate::UnityEngine::Rendering::UnifiedRayTracing::AccelStructInstances_RTInstance>>;
            inst fn get_instanceListValid() -> bool;
            inst fn get_instances() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyCollection_1<__il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::AccelStructInstances_InstanceEntry>>>;
            inst fn get_vertexBuffer() -> __il::Gc<crate::UnityEngine::GraphicsBuffer>;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+UnifiedRayTracing+AccelStructInstances+InstanceEntry"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UnifiedRayTracing", "AccelStructInstances/InstanceEntry", feature = "UnityEngine+Rendering+UnifiedRayTracing+AccelStructInstances+InstanceEntry")]
    class AccelStructInstances_InstanceEntry: __il::Il2CppObject {
        fields {
            pub geometryPoolHandle: crate::UnityEngine::Rendering::UnifiedRayTracing::GeometryPoolHandle,
            pub indexInInstanceBuffer: crate::UnityEngine::Rendering::UnifiedRayTracing::BlockAllocator_Allocation,
            pub instanceMask: u32,
            pub vertexOffset: u32,
            pub indexOffset: u32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+UnifiedRayTracing+AccelStructInstances+RTInstance"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UnifiedRayTracing", "AccelStructInstances/RTInstance", feature = "UnityEngine+Rendering+UnifiedRayTracing+AccelStructInstances+RTInstance")]
    struct AccelStructInstances_RTInstance {
        fields {
            pub localToWorld: crate::Unity::Mathematics::float4x4,
            pub previousLocalToWorld: crate::Unity::Mathematics::float4x4,
            pub localToWorldNormals: crate::Unity::Mathematics::float4x4,
            pub renderingLayerMask: u32,
            pub instanceMask: u32,
            pub userMaterialID: u32,
            pub geometryIndex: u32,
        }
    }
}
