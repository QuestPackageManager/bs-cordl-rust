use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RadeonRays+BvhCheck")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RadeonRays", "BvhCheck", feature = "UnityEngine+Rendering+RadeonRays+BvhCheck")]
    class BvhCheck: __il::Il2CppObject {
        consts {
            kInvalidID: u32 = 4294967295u32;
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+RadeonRays+BvhCheck+Triangle")]
            pub Triangle = crate::UnityEngine::Rendering::RadeonRays::BvhCheck_Triangle;
            #[cfg(feature = "UnityEngine+Rendering+RadeonRays+BvhCheck+VertexBuffers")]
            pub VertexBuffers = crate::UnityEngine::Rendering::RadeonRays::BvhCheck_VertexBuffers;
            #[cfg(feature = "UnityEngine+Rendering+RadeonRays+BvhCheck+VertexBuffersCPU")]
            pub VertexBuffersCPU = crate::UnityEngine::Rendering::RadeonRays::BvhCheck_VertexBuffersCPU;
        }
        methods {
            static fn CheckConsistency_BvhCheck_VertexBuffers_BottomLevelLevelAccelStruct0(bvhVertexBuffers: __il::Gc<crate::UnityEngine::Rendering::RadeonRays::BvhCheck_VertexBuffers>, bvh: crate::UnityEngine::Rendering::RadeonRays::BottomLevelLevelAccelStruct, primitiveCount: u32) -> f64 = "CheckConsistency";
            static fn CheckConsistency_BvhCheck_VertexBuffers_GraphicsBuffer_GraphicsBuffer_u32_BvhHeader_u32_3(bvhVertexBuffers: __il::Gc<crate::UnityEngine::Rendering::RadeonRays::BvhCheck_VertexBuffers>, bvhBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>, bvhBufferOffset: u32, bvhLeavesBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>, bvhLeavesBufferOffset: u32, header: crate::UnityEngine::Rendering::RadeonRays::BvhHeader, primitiveCount: u32) -> f64 = "CheckConsistency";
            static fn CheckConsistency_BvhCheck_VertexBuffers_GraphicsBuffer_GraphicsBuffer_u32_u32_2(bvhVertexBuffers: __il::Gc<crate::UnityEngine::Rendering::RadeonRays::BvhCheck_VertexBuffers>, bvhBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>, bvhBufferOffset: u32, bvhLeavesBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>, bvhLeavesBufferOffset: u32, primitiveCount: u32) -> f64 = "CheckConsistency";
            static fn CheckConsistency_GraphicsBuffer_u32_1(bvhBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>, bvhBufferOffset: u32, primitiveCount: u32) -> f64 = "CheckConsistency";
            static fn Convert(info: crate::UnityEngine::Rendering::RadeonRays::MeshBuildInfo) -> __il::Gc<crate::UnityEngine::Rendering::RadeonRays::BvhCheck_VertexBuffers>;
            static fn DownloadVertexData(vertexBuffers: __il::Gc<crate::UnityEngine::Rendering::RadeonRays::BvhCheck_VertexBuffers>) -> __il::Gc<crate::UnityEngine::Rendering::RadeonRays::BvhCheck_VertexBuffersCPU>;
            static fn ExtractBits(value: u32, startBit: i32, count: i32) -> i32;
            static fn GetAabb(bvhVertexBuffers: __il::Gc<crate::UnityEngine::Rendering::RadeonRays::BvhCheck_VertexBuffersCPU>, bvhNodes: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RadeonRays::BvhNode>>, bvhLeafNodes: __il::Gc<__il::Il2CppArray<crate::Unity::Mathematics::uint4>>, nodeAddr: u32, isTopLevel: bool) -> __il::Gc<crate::UnityEngine::Rendering::RadeonRays::AABB>;
            static fn GetFaceIndices(indices: __il::Gc<__il::Il2CppArray<u32>>, triangleIdx: u32) -> crate::Unity::Mathematics::uint3;
            static fn GetLeafNodeFirstPrim(nodeAddr: u32) -> u32;
            static fn GetLeafNodePrimCount(nodeAddr: u32) -> u32;
            static fn GetTriangle(vertices: __il::Gc<__il::Il2CppArray<f32>>, stride: u32, idx: crate::Unity::Mathematics::uint3) -> crate::UnityEngine::Rendering::RadeonRays::BvhCheck_Triangle;
            static fn GetVertex(vertices: __il::Gc<__il::Il2CppArray<f32>>, stride: u32, idx: u32) -> crate::Unity::Mathematics::float3;
            static fn IsLeafNode(nodeAddr: u32) -> bool;
            ctor fn New();
            static fn NodeSahCost(nodeAddr: u32, nodeAabb: __il::Gc<crate::UnityEngine::Rendering::RadeonRays::AABB>, parentAabb: __il::Gc<crate::UnityEngine::Rendering::RadeonRays::AABB>) -> f64;
            static fn SurfaceArea(aabb: __il::Gc<crate::UnityEngine::Rendering::RadeonRays::AABB>) -> f64;
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RadeonRays+BvhCheck+Triangle")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RadeonRays", "BvhCheck/Triangle", feature = "UnityEngine+Rendering+RadeonRays+BvhCheck+Triangle")]
    struct BvhCheck_Triangle {
        fields {
            pub v0: crate::Unity::Mathematics::float3,
            pub v1: crate::Unity::Mathematics::float3,
            pub v2: crate::Unity::Mathematics::float3,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RadeonRays+BvhCheck+VertexBuffers")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RadeonRays", "BvhCheck/VertexBuffers", feature = "UnityEngine+Rendering+RadeonRays+BvhCheck+VertexBuffers")]
    class BvhCheck_VertexBuffers: __il::Il2CppObject {
        fields {
            pub vertices: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
            pub indices: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
            pub vertexBufferOffset: u32,
            pub vertexCount: u32,
            pub vertexStride: u32,
            pub indexBufferOffset: u32,
            pub indexFormat: crate::UnityEngine::Rendering::RadeonRays::IndexFormat,
            pub indexCount: u32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RadeonRays+BvhCheck+VertexBuffersCPU")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RadeonRays", "BvhCheck/VertexBuffersCPU", feature = "UnityEngine+Rendering+RadeonRays+BvhCheck+VertexBuffersCPU")]
    class BvhCheck_VertexBuffersCPU: __il::Il2CppObject {
        fields {
            pub vertices: __il::Gc<__il::Il2CppArray<f32>>,
            pub indices: __il::Gc<__il::Il2CppArray<u32>>,
            pub vertexStride: u32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
