use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RadeonRays+HlbvhBuilder")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RadeonRays", "HlbvhBuilder", feature = "UnityEngine+Rendering+RadeonRays+HlbvhBuilder")]
    class HlbvhBuilder: __il::Il2CppObject {
        fields {
            pub shaderBuildHlbvh: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub kernelInit: i32,
            pub kernelCalculateAabb: i32,
            pub kernelCalculateMortonCodes: i32,
            pub kernelBuildTreeBottomUp: i32,
            pub radixSort: __il::Gc<crate::UnityEngine::Rendering::RadeonRays::RadixSort>,
        }
        consts {
            kGroupSize: u32 = 256u32;
            kTrianglesPerGroup: u32 = 2048u32;
            kTrianglesPerThread: u32 = 8u32;
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+RadeonRays+HlbvhBuilder+ScratchBufferLayout")]
            pub ScratchBufferLayout = crate::UnityEngine::Rendering::RadeonRays::HlbvhBuilder_ScratchBufferLayout;
        }
        methods {
            inst fn BindKernelArguments(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, kernel: i32, vertices: __il::Gc<crate::UnityEngine::GraphicsBuffer>, indices: __il::Gc<crate::UnityEngine::GraphicsBuffer>, scratch: __il::Gc<crate::UnityEngine::GraphicsBuffer>, scratchLayout: crate::UnityEngine::Rendering::RadeonRays::HlbvhBuilder_ScratchBufferLayout, result: crate::UnityEngine::Rendering::RadeonRays::BottomLevelLevelAccelStruct, setSortedCodes: bool);
            inst fn Execute(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, vertices: __il::Gc<crate::UnityEngine::GraphicsBuffer>, verticesOffset: i32, vertexStride: u32, indices: __il::Gc<crate::UnityEngine::GraphicsBuffer>, indicesOffset: i32, baseIndex: i32, indexFormat: crate::UnityEngine::Rendering::RadeonRays::IndexFormat, triangleCount: u32, scratch: __il::Gc<crate::UnityEngine::GraphicsBuffer>, result: __il::ByRef<crate::UnityEngine::Rendering::RadeonRays::BottomLevelLevelAccelStruct>);
            static fn GetBvhNodeCount(leafCount: u32) -> u32;
            inst fn GetResultDataSizeInDwords(triangleCount: u32) -> u32;
            inst fn GetScratchDataSizeInDwords(triangleCount: u32) -> u32;
            ctor fn New(shaders: __il::Gc<crate::UnityEngine::Rendering::RadeonRays::RadeonRaysShaders>);
            inst fn _ctor(shaders: __il::Gc<crate::UnityEngine::Rendering::RadeonRays::RadeonRaysShaders>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RadeonRays+HlbvhBuilder+ScratchBufferLayout")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RadeonRays", "HlbvhBuilder/ScratchBufferLayout", feature = "UnityEngine+Rendering+RadeonRays+HlbvhBuilder+ScratchBufferLayout")]
    struct HlbvhBuilder_ScratchBufferLayout {
        fields {
            pub PrimitiveRefs: u32,
            pub MortonCodes: u32,
            pub SortedPrimitiveRefs: u32,
            pub SortedMortonCodes: u32,
            pub SortMemory: u32,
            pub Aabb: u32,
            pub LeafParents: u32,
            pub InternalNodeRange: u32,
            pub TotalSize: u32,
        }
        methods {
            static fn Create(triangleCount: u32) -> crate::UnityEngine::Rendering::RadeonRays::HlbvhBuilder_ScratchBufferLayout;
            inst fn Reserve(_cordl_size: u32) -> u32;
        }
    }
}
