use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UnifiedRayTracing+BLASPositionsPool")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UnifiedRayTracing", "BLASPositionsPool", feature = "UnityEngine+Rendering+UnifiedRayTracing+BLASPositionsPool")]
    class BLASPositionsPool: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_VerticesBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
            pub m_VerticesAllocator: crate::UnityEngine::Rendering::UnifiedRayTracing::BlockAllocator,
            pub m_CopyPositionsShader: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub m_CopyVerticesKernel: i32,
            pub m_CopyShader: __il::Gc<crate::UnityEngine::ComputeShader>,
        }
        consts {
            VertexSizeInDwords: i32 = 3i32;
            intialVertexCount: i32 = 1000i32;
            kItemsPerWorkgroup: u32 = 6144u32;
        }
        methods {
            inst fn Add(info: crate::UnityEngine::Rendering::UnifiedRayTracing::VertexBufferChunk, verticesAllocation: __il::ByRefMut<crate::UnityEngine::Rendering::UnifiedRayTracing::BlockAllocator_Allocation>);
            inst fn Clear();
            inst fn Dispose();
            ctor fn New(copyPositionsShader: __il::Gc<crate::UnityEngine::ComputeShader>, copyShader: __il::Gc<crate::UnityEngine::ComputeShader>);
            inst fn Remove(verticesAllocation: __il::ByRefMut<crate::UnityEngine::Rendering::UnifiedRayTracing::BlockAllocator_Allocation>);
            inst fn _ctor(copyPositionsShader: __il::Gc<crate::UnityEngine::ComputeShader>, copyShader: __il::Gc<crate::UnityEngine::ComputeShader>) = ".ctor";
            inst fn get_VertexBuffer() -> __il::Gc<crate::UnityEngine::GraphicsBuffer>;
        }
    }
}
