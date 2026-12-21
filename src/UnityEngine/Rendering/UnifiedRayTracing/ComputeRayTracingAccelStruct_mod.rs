use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UnifiedRayTracing+ComputeRayTracingAccelStruct")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UnifiedRayTracing", "ComputeRayTracingAccelStruct", feature = "UnityEngine+Rendering+UnifiedRayTracing+ComputeRayTracingAccelStruct")]
    class ComputeRayTracingAccelStruct: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
            crate::UnityEngine::Rendering::UnifiedRayTracing::IRayTracingAccelStruct,
        }
        fields {
            pub m_HandleObfuscation: u32,
            pub m_RadeonRaysAPI: __il::Gc<crate::UnityEngine::Rendering::RadeonRays::RadeonRaysAPI>,
            pub m_BuildFlags: crate::UnityEngine::Rendering::UnifiedRayTracing::BuildFlags,
            pub m_Counter: __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::ReferenceCounter>,
            pub m_Blases: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::System::ValueTuple_2<i32, i32>, __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::ComputeRayTracingAccelStruct_MeshBlas>>>,
            pub m_BlasAllocator: crate::UnityEngine::Rendering::UnifiedRayTracing::BlockAllocator,
            pub m_BlasBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
            pub m_BlasLeavesAllocator: crate::UnityEngine::Rendering::UnifiedRayTracing::BlockAllocator,
            pub m_BlasLeavesBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
            pub m_BlasPositions: __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::BLASPositionsPool>,
            pub m_TopLevelAccelStruct: crate::System::Nullable_1<crate::UnityEngine::Rendering::RadeonRays::TopLevelAccelStruct>,
            pub m_CopyShader: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub m_RadeonInstances: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::ComputeRayTracingAccelStruct_RadeonRaysInstance>>>,
            pub m_FreeHandles: __il::Gc<crate::System::Collections::Generic::Queue_1<u32>>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+UnifiedRayTracing+ComputeRayTracingAccelStruct+MeshBlas")]
            pub MeshBlas = crate::UnityEngine::Rendering::UnifiedRayTracing::ComputeRayTracingAccelStruct_MeshBlas;
            #[cfg(feature = "UnityEngine+Rendering+UnifiedRayTracing+ComputeRayTracingAccelStruct+RadeonRaysInstance")]
            pub RadeonRaysInstance = crate::UnityEngine::Rendering::UnifiedRayTracing::ComputeRayTracingAccelStruct_RadeonRaysInstance;
            #[cfg(feature = "UnityEngine+Rendering+UnifiedRayTracing+ComputeRayTracingAccelStruct+Triangle")]
            pub Triangle = crate::UnityEngine::Rendering::UnifiedRayTracing::ComputeRayTracingAccelStruct_Triangle;
        }
        methods {
            inst fn AddInstance(meshInstance: crate::UnityEngine::Rendering::UnifiedRayTracing::MeshInstanceDesc) -> i32;
            inst fn AllocateBlas(mesh: __il::Gc<crate::UnityEngine::Mesh>, submeshIndex: i32, blas: __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::ComputeRayTracingAccelStruct_MeshBlas>);
            inst fn AllocateBlasInternalNodes(allocationNodeCount: i32) -> crate::UnityEngine::Rendering::UnifiedRayTracing::BlockAllocator_Allocation;
            inst fn AllocateBlasLeafNodes(allocationNodeCount: i32) -> crate::UnityEngine::Rendering::UnifiedRayTracing::BlockAllocator_Allocation;
            inst fn Bind_ComputeShader_i32_1(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, name: __il::Gc<__il::Il2CppString>, shader: __il::Gc<crate::UnityEngine::ComputeShader>, kernelIndex: i32) = "Bind";
            inst fn Bind_IRayTracingShader0(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, name: __il::Gc<__il::Il2CppString>, shader: __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::IRayTracingShader>) = "Bind";
            inst fn Build(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, scratchBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>);
            inst fn BuildMissingBottomLevelAccelStructs(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, scratchBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>);
            inst fn BuildTopLevelAccelStruct(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, scratchBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>);
            inst fn CheckInstanceHandleIsValid(instanceHandle: i32);
            inst fn ClearInstances();
            inst fn ConvertFlagsToGpuBuild(flags: crate::UnityEngine::Rendering::UnifiedRayTracing::BuildFlags) -> crate::UnityEngine::Rendering::RadeonRays::BuildFlags;
            static fn ConvertTranform_Matrix4x4_0(input: crate::UnityEngine::Matrix4x4) -> crate::UnityEngine::Rendering::RadeonRays::Transform = "ConvertTranform";
            static fn ConvertTranform_Transform1(input: crate::UnityEngine::Rendering::RadeonRays::Transform) -> crate::UnityEngine::Matrix4x4 = "ConvertTranform";
            inst fn CreateBvh(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, scratchBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>);
            inst fn DeleteMeshBlas(geomKey: crate::System::ValueTuple_2<i32, i32>, blas: __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::ComputeRayTracingAccelStruct_MeshBlas>);
            inst fn Dispose();
            inst fn FreeTopLevelAccelStruct();
            inst fn GetBuildScratchBufferRequiredSizeInBytes() -> u64;
            inst fn GetBvhBuildScratchBufferSizeInDwords() -> u64;
            static fn GetFaceIndices(indices: __il::Gc<crate::System::Collections::Generic::List_1<i32>>, triangleIdx: i32) -> crate::Unity::Mathematics::int3;
            inst fn GetOrAllocateMeshBlas(mesh: __il::Gc<crate::UnityEngine::Mesh>, subMeshIndex: i32) -> __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::ComputeRayTracingAccelStruct_MeshBlas>;
            static fn GetTriangle(vertices: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector3>>, idx: crate::Unity::Mathematics::int3) -> crate::UnityEngine::Rendering::UnifiedRayTracing::ComputeRayTracingAccelStruct_Triangle;
            inst fn LoadIndexBuffer(mesh: __il::Gc<crate::UnityEngine::Mesh>) -> __il::Gc<crate::UnityEngine::GraphicsBuffer>;
            inst fn LoadPositionBuffer(mesh: __il::Gc<crate::UnityEngine::Mesh>, stride: __il::ByRefMut<i32>, offset: __il::ByRefMut<i32>) -> __il::Gc<crate::UnityEngine::GraphicsBuffer>;
            ctor fn New(options: __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::AccelerationStructureOptions>, resources: __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::RayTracingResources>, counter: __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::ReferenceCounter>, blasBufferInitialSizeBytes: i32);
            inst fn NewHandle() -> i32;
            inst fn ReleaseHandle(handle: i32);
            inst fn RemoveInstance(instanceHandle: i32);
            inst fn UpdateInstanceID(instanceHandle: i32, instanceID: u32);
            inst fn UpdateInstanceMask(instanceHandle: i32, mask: u32);
            inst fn UpdateInstanceTransform(instanceHandle: i32, localToWorldMatrix: crate::UnityEngine::Matrix4x4);
            inst fn _ctor(options: __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::AccelerationStructureOptions>, resources: __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::RayTracingResources>, counter: __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::ReferenceCounter>, blasBufferInitialSizeBytes: i32) = ".ctor";
            inst fn get_bottomLevelBvhBuffer() -> __il::Gc<crate::UnityEngine::GraphicsBuffer>;
            inst fn get_instanceInfoBuffer() -> __il::Gc<crate::UnityEngine::GraphicsBuffer>;
            inst fn get_topLevelBvhBuffer() -> __il::Gc<crate::UnityEngine::GraphicsBuffer>;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+UnifiedRayTracing+ComputeRayTracingAccelStruct+MeshBlas"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UnifiedRayTracing", "ComputeRayTracingAccelStruct/MeshBlas", feature = "UnityEngine+Rendering+UnifiedRayTracing+ComputeRayTracingAccelStruct+MeshBlas")]
    class ComputeRayTracingAccelStruct_MeshBlas: __il::Il2CppObject {
        fields {
            pub buildInfo: crate::UnityEngine::Rendering::RadeonRays::MeshBuildInfo,
            pub bvhAlloc: crate::UnityEngine::Rendering::UnifiedRayTracing::BlockAllocator_Allocation,
            pub bvhLeavesAlloc: crate::UnityEngine::Rendering::UnifiedRayTracing::BlockAllocator_Allocation,
            pub blasVertices: crate::UnityEngine::Rendering::UnifiedRayTracing::BlockAllocator_Allocation,
            pub bvhBuilt: bool,
            pub refCount: u32,
        }
        methods {
            inst fn DecRef();
            inst fn IncRef();
            inst fn IsUnreferenced() -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+UnifiedRayTracing+ComputeRayTracingAccelStruct+RadeonRaysInstance"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UnifiedRayTracing", "ComputeRayTracingAccelStruct/RadeonRaysInstance", feature = "UnityEngine+Rendering+UnifiedRayTracing+ComputeRayTracingAccelStruct+RadeonRaysInstance")]
    class ComputeRayTracingAccelStruct_RadeonRaysInstance: __il::Il2CppObject {
        fields {
            pub geomKey: crate::System::ValueTuple_2<i32, i32>,
            pub blas: __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::ComputeRayTracingAccelStruct_MeshBlas>,
            pub instanceMask: u32,
            pub triangleCullingEnabled: bool,
            pub invertTriangleCulling: bool,
            pub userInstanceID: u32,
            pub opaqueGeometry: bool,
            pub localToWorldTransform: crate::UnityEngine::Rendering::RadeonRays::Transform,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+UnifiedRayTracing+ComputeRayTracingAccelStruct+Triangle"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UnifiedRayTracing", "ComputeRayTracingAccelStruct/Triangle", feature = "UnityEngine+Rendering+UnifiedRayTracing+ComputeRayTracingAccelStruct+Triangle")]
    struct ComputeRayTracingAccelStruct_Triangle {
        fields {
            pub v0: crate::Unity::Mathematics::float3,
            pub v1: crate::Unity::Mathematics::float3,
            pub v2: crate::Unity::Mathematics::float3,
        }
    }
}
