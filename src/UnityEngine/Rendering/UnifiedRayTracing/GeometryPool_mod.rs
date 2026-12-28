use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UnifiedRayTracing+GeometryPool")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UnifiedRayTracing", "GeometryPool", feature = "UnityEngine+Rendering+UnifiedRayTracing+GeometryPool")]
    class GeometryPool: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_GlobalIndexBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
            pub m_GlobalVertexBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
            pub m_GlobalMeshChunkTableEntryBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
            pub m_DummyBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
            pub m_MaxVertCounts: i32,
            pub m_MaxIndexCounts: i32,
            pub m_MaxMeshChunkTableEntriesCount: i32,
            pub m_VertexAllocator: crate::UnityEngine::Rendering::UnifiedRayTracing::BlockAllocator,
            pub m_IndexAllocator: crate::UnityEngine::Rendering::UnifiedRayTracing::BlockAllocator,
            pub m_MeshChunkTableAllocator: crate::UnityEngine::Rendering::UnifiedRayTracing::BlockAllocator,
            pub m_MeshHashToGeoSlot: crate::Unity::Collections::NativeParallelHashMap_2<u32, i32>,
            pub m_GeoSlots: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::UnifiedRayTracing::GeometryPool_GeometrySlot>>,
            pub m_FreeGeoSlots: crate::Unity::Collections::NativeList_1<i32>,
            pub m_GeoPoolEntryHashToSlot: crate::Unity::Collections::NativeParallelHashMap_2<u32, crate::UnityEngine::Rendering::UnifiedRayTracing::GeometryPoolHandle>,
            pub m_GeoPoolEntrySlots: crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::UnifiedRayTracing::GeometryPool_GeoPoolEntrySlot>,
            pub m_FreeGeoPoolEntrySlots: crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::UnifiedRayTracing::GeometryPoolHandle>,
            pub m_InputBufferReferences: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::GraphicsBuffer>>>,
            pub m_CopyShader: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub m_GeometryPoolKernelsCS: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub m_KernelMainUpdateIndexBuffer16: i32,
            pub m_KernelMainUpdateIndexBuffer32: i32,
            pub m_KernelMainUpdateVertexBuffer: i32,
            pub m_CmdBuffer: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>,
            pub m_MustClearCmdBuffer: bool,
            pub m_PendingCmds: i32,
        }
        consts {
            IndexBufferTarget: crate::UnityEngine::GraphicsBuffer_Target = <crate::UnityEngine::GraphicsBuffer_Target>::Structured;
            InvalidHandle: i32 = -1i32;
            VertexBufferTarget: crate::UnityEngine::GraphicsBuffer_Target = <crate::UnityEngine::GraphicsBuffer_Target>::Structured;
            kMaxThreadGroupsPerDispatch: i32 = 65535i32;
            kThreadGroupSize: i32 = 256i32;
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+UnifiedRayTracing+GeometryPool+GeoPoolEntrySlot")]
            pub GeoPoolEntrySlot = crate::UnityEngine::Rendering::UnifiedRayTracing::GeometryPool_GeoPoolEntrySlot;
            #[cfg(feature = "UnityEngine+Rendering+UnifiedRayTracing+GeometryPool+GeoPoolShaderIDs")]
            pub GeoPoolShaderIDs = crate::UnityEngine::Rendering::UnifiedRayTracing::GeometryPool_GeoPoolShaderIDs;
            #[cfg(feature = "UnityEngine+Rendering+UnifiedRayTracing+GeometryPool+GeometrySlot")]
            pub GeometrySlot = crate::UnityEngine::Rendering::UnifiedRayTracing::GeometryPool_GeometrySlot;
            #[cfg(feature = "UnityEngine+Rendering+UnifiedRayTracing+GeometryPool+MeshChunk")]
            pub MeshChunk = crate::UnityEngine::Rendering::UnifiedRayTracing::GeometryPool_MeshChunk;
            #[cfg(feature = "UnityEngine+Rendering+UnifiedRayTracing+GeometryPool+VertexBufferAttribInfo")]
            pub VertexBufferAttribInfo = crate::UnityEngine::Rendering::UnifiedRayTracing::GeometryPool_VertexBufferAttribInfo;
        }
        methods {
            inst fn AddIndexUpdateCommand(cmdBuffer: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, inputFormat: crate::UnityEngine::Rendering::IndexFormat, inputBuffer: __il::ByRef<__il::Gc<crate::UnityEngine::GraphicsBuffer>>, location: __il::ByRef<crate::UnityEngine::Rendering::UnifiedRayTracing::BlockAllocator_Allocation>, firstVertex: i32, inputOffset: i32, indexCount: i32, outputOffset: i32, outputIdxBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>);
            inst fn AddVertexUpdateCommand(cmdBuffer: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, baseVertexOffset: i32, pos: __il::ByRef<crate::UnityEngine::Rendering::UnifiedRayTracing::GeometryPool_VertexBufferAttribInfo>, uv0: __il::ByRef<crate::UnityEngine::Rendering::UnifiedRayTracing::GeometryPool_VertexBufferAttribInfo>, uv1: __il::ByRef<crate::UnityEngine::Rendering::UnifiedRayTracing::GeometryPool_VertexBufferAttribInfo>, n: __il::ByRef<crate::UnityEngine::Rendering::UnifiedRayTracing::GeometryPool_VertexBufferAttribInfo>, location: __il::ByRef<crate::UnityEngine::Rendering::UnifiedRayTracing::BlockAllocator_Allocation>, outputVertexBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>);
            inst fn AllocateCommandBuffer() -> __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>;
            inst fn AllocateGeo(mesh: __il::Gc<crate::UnityEngine::Mesh>, allocationHandle: __il::ByRefMut<i32>) -> bool;
            inst fn CalcIndexCount(bufferByteSize: i32) -> i32;
            inst fn CalcMeshChunkTablesCount(bufferByteSize: i32) -> i32;
            inst fn CalcVertexCount(bufferByteSize: i32) -> i32;
            inst fn CalculateClusterHash(mesh: __il::Gc<crate::UnityEngine::Mesh>, submeshData: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::UnifiedRayTracing::GeometryPoolSubmeshData>>) -> u32;
            inst fn DeallocateGeoPoolEntrySlot_ByRefMut1(geoPoolEntrySlot: __il::ByRefMut<crate::UnityEngine::Rendering::UnifiedRayTracing::GeometryPool_GeoPoolEntrySlot>) = "DeallocateGeoPoolEntrySlot";
            inst fn DeallocateGeoPoolEntrySlot_GeometryPoolHandle0(handle: crate::UnityEngine::Rendering::UnifiedRayTracing::GeometryPoolHandle) = "DeallocateGeoPoolEntrySlot";
            inst fn DeallocateGeometrySlot_ByRefMut0(slot: __il::ByRefMut<crate::UnityEngine::Rendering::UnifiedRayTracing::GeometryPool_GeometrySlot>) = "DeallocateGeometrySlot";
            inst fn DeallocateGeometrySlot_i32_1(geoSlotHandle: i32) = "DeallocateGeometrySlot";
            inst fn Dispose();
            inst fn DisposeInputBuffers();
            static fn DivUp(x: i32, y: i32) -> i32;
            inst fn FNVHash(prevHash: u32, dword: u32) -> u32;
            static fn FindSubmeshEntryInDesc(submeshIndex: i32, submeshData: __il::ByRef<__il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::UnifiedRayTracing::GeometryPoolSubmeshData>>>) -> i32;
            inst fn GetEntryGeomAllocation(handle: crate::UnityEngine::Rendering::UnifiedRayTracing::GeometryPoolHandle) -> crate::UnityEngine::Rendering::UnifiedRayTracing::GeometryPool_GeometrySlot;
            inst fn GetEntryInfo(handle: crate::UnityEngine::Rendering::UnifiedRayTracing::GeometryPoolHandle) -> crate::UnityEngine::Rendering::UnifiedRayTracing::GeometryPoolEntryInfo;
            inst fn GetFormatByteCount(format: crate::UnityEngine::Rendering::VertexAttributeFormat) -> i32;
            inst fn GetHandle(mesh: __il::Gc<crate::UnityEngine::Mesh>) -> crate::UnityEngine::Rendering::UnifiedRayTracing::GeometryPoolHandle;
            static fn GetIndexByteSize() -> i32;
            inst fn GetInstanceGeometryIndex(mesh: __il::Gc<crate::UnityEngine::Mesh>) -> i32;
            static fn GetMeshChunkTableEntryByteSize() -> i32;
            static fn GetVertexByteSize() -> i32;
            inst fn LoadIndexBuffer(mesh: __il::Gc<crate::UnityEngine::Mesh>) -> __il::Gc<crate::UnityEngine::GraphicsBuffer>;
            inst fn LoadKernels(geometryPoolShader: __il::Gc<crate::UnityEngine::ComputeShader>);
            inst fn LoadVertexAttribInfo(mesh: __il::Gc<crate::UnityEngine::Mesh>, attribute: crate::UnityEngine::Rendering::VertexAttribute, output: __il::ByRefMut<crate::UnityEngine::Rendering::UnifiedRayTracing::GeometryPool_VertexBufferAttribInfo>);
            ctor fn New(desc: __il::ByRef<crate::UnityEngine::Rendering::UnifiedRayTracing::GeometryPoolDesc>, geometryPoolShader: __il::Gc<crate::UnityEngine::ComputeShader>, copyShader: __il::Gc<crate::UnityEngine::ComputeShader>);
            inst fn Register_ByRef1(entryDesc: __il::ByRef<crate::UnityEngine::Rendering::UnifiedRayTracing::GeometryPoolEntryDesc>, outHandle: __il::ByRefMut<crate::UnityEngine::Rendering::UnifiedRayTracing::GeometryPoolHandle>) -> bool = "Register";
            inst fn Register_Mesh0(mesh: __il::Gc<crate::UnityEngine::Mesh>, outHandle: __il::ByRefMut<crate::UnityEngine::Rendering::UnifiedRayTracing::GeometryPoolHandle>) -> bool = "Register";
            inst fn SendGpuCommands();
            inst fn Unregister(handle: crate::UnityEngine::Rendering::UnifiedRayTracing::GeometryPoolHandle);
            inst fn UpdateGeoGpuState(mesh: __il::Gc<crate::UnityEngine::Mesh>, handle: crate::UnityEngine::Rendering::UnifiedRayTracing::GeometryPoolHandle);
            inst fn _ctor(desc: __il::ByRef<crate::UnityEngine::Rendering::UnifiedRayTracing::GeometryPoolDesc>, geometryPoolShader: __il::Gc<crate::UnityEngine::ComputeShader>, copyShader: __il::Gc<crate::UnityEngine::ComputeShader>) = ".ctor";
            inst fn get_globalIndexBuffer() -> __il::Gc<crate::UnityEngine::GraphicsBuffer>;
            inst fn get_globalMeshChunkTableEntryBuffer() -> __il::Gc<crate::UnityEngine::GraphicsBuffer>;
            inst fn get_globalVertexBuffer() -> __il::Gc<crate::UnityEngine::GraphicsBuffer>;
            inst fn get_globalVertexBufferStrideBytes() -> i32;
            inst fn get_indicesCount() -> i32;
            inst fn get_meshChunkTablesEntryCount() -> i32;
            inst fn get_verticesCount() -> i32;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+UnifiedRayTracing+GeometryPool+GeoPoolEntrySlot"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UnifiedRayTracing", "GeometryPool/GeoPoolEntrySlot", feature = "UnityEngine+Rendering+UnifiedRayTracing+GeometryPool+GeoPoolEntrySlot")]
    struct GeometryPool_GeoPoolEntrySlot {
        fields {
            pub refCount: u32,
            pub hash: u32,
            pub geoSlotHandle: i32,
        }
        methods {
            inst fn get_valid() -> bool;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+UnifiedRayTracing+GeometryPool+GeoPoolShaderIDs"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UnifiedRayTracing", "GeometryPool/GeoPoolShaderIDs", feature = "UnityEngine+Rendering+UnifiedRayTracing+GeometryPool+GeoPoolShaderIDs")]
    class GeometryPool_GeoPoolShaderIDs: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UnifiedRayTracing+GeometryPool+GeometrySlot")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UnifiedRayTracing", "GeometryPool/GeometrySlot", feature = "UnityEngine+Rendering+UnifiedRayTracing+GeometryPool+GeometrySlot")]
    struct GeometryPool_GeometrySlot {
        fields {
            pub refCount: u32,
            pub hash: u32,
            pub meshChunkTableAlloc: crate::UnityEngine::Rendering::UnifiedRayTracing::BlockAllocator_Allocation,
            pub meshChunks: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::UnifiedRayTracing::GeometryPool_MeshChunk>,
            pub hasGPUData: bool,
        }
        methods {
            inst fn get_valid() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UnifiedRayTracing+GeometryPool+MeshChunk")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UnifiedRayTracing", "GeometryPool/MeshChunk", feature = "UnityEngine+Rendering+UnifiedRayTracing+GeometryPool+MeshChunk")]
    struct GeometryPool_MeshChunk {
        fields {
            pub vertexAlloc: crate::UnityEngine::Rendering::UnifiedRayTracing::BlockAllocator_Allocation,
            pub indexAlloc: crate::UnityEngine::Rendering::UnifiedRayTracing::BlockAllocator_Allocation,
        }
        methods {
            inst fn EncodeGPUEntry() -> crate::UnityEngine::Rendering::UnifiedRayTracing::GeoPoolMeshChunk;
            static fn get_Invalid() -> crate::UnityEngine::Rendering::UnifiedRayTracing::GeometryPool_MeshChunk;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+UnifiedRayTracing+GeometryPool+VertexBufferAttribInfo"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UnifiedRayTracing", "GeometryPool/VertexBufferAttribInfo", feature = "UnityEngine+Rendering+UnifiedRayTracing+GeometryPool+VertexBufferAttribInfo")]
    struct GeometryPool_VertexBufferAttribInfo {
        fields {
            pub buffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
            pub stride: i32,
            pub offset: i32,
            pub byteCount: i32,
        }
        methods {
            inst fn get_valid() -> bool;
        }
    }
}
