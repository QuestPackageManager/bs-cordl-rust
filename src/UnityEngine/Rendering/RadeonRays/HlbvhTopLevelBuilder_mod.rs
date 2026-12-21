use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RadeonRays+HlbvhTopLevelBuilder")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RadeonRays", "HlbvhTopLevelBuilder", feature = "UnityEngine+Rendering+RadeonRays+HlbvhTopLevelBuilder")]
    class HlbvhTopLevelBuilder: __il::Il2CppObject {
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
            #[cfg(feature = "UnityEngine+Rendering+RadeonRays+HlbvhTopLevelBuilder+ScratchBufferLayout")]
            pub ScratchBufferLayout = crate::UnityEngine::Rendering::RadeonRays::HlbvhTopLevelBuilder_ScratchBufferLayout;
        }
        methods {
            inst fn AllocateResultBuffers(instanceCount: u32, accelStruct: __il::ByRefMut<crate::UnityEngine::Rendering::RadeonRays::TopLevelAccelStruct>);
            inst fn BindKernelArguments(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, kernel: i32, scratch: __il::Gc<crate::UnityEngine::GraphicsBuffer>, scratchLayout: crate::UnityEngine::Rendering::RadeonRays::HlbvhTopLevelBuilder_ScratchBufferLayout, accelStruct: crate::UnityEngine::Rendering::RadeonRays::TopLevelAccelStruct, setSortedCodes: bool);
            inst fn CreateEmpty(accelStruct: __il::ByRefMut<crate::UnityEngine::Rendering::RadeonRays::TopLevelAccelStruct>);
            inst fn Execute(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, scratch: __il::Gc<crate::UnityEngine::GraphicsBuffer>, accelStruct: __il::ByRefMut<crate::UnityEngine::Rendering::RadeonRays::TopLevelAccelStruct>);
            static fn GetBvhNodeCount(leafCount: u32) -> u32;
            inst fn GetScratchDataSizeInDwords(instanceCount: u32) -> u64;
            ctor fn New(shaders: __il::Gc<crate::UnityEngine::Rendering::RadeonRays::RadeonRaysShaders>);
            inst fn _ctor(shaders: __il::Gc<crate::UnityEngine::Rendering::RadeonRays::RadeonRaysShaders>) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RadeonRays+HlbvhTopLevelBuilder+ScratchBufferLayout"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RadeonRays", "HlbvhTopLevelBuilder/ScratchBufferLayout", feature = "UnityEngine+Rendering+RadeonRays+HlbvhTopLevelBuilder+ScratchBufferLayout")]
    struct HlbvhTopLevelBuilder_ScratchBufferLayout {
        fields {
            pub Aabb: u32,
            pub MortonCodes: u32,
            pub PrimitiveRefs: u32,
            pub SortedMortonCodes: u32,
            pub SortedPrimitiveRefs: u32,
            pub SortMemory: u32,
            pub InternalNodeRange: u32,
            pub TotalSize: u32,
        }
        methods {
            static fn Create(instanceCount: u32) -> crate::UnityEngine::Rendering::RadeonRays::HlbvhTopLevelBuilder_ScratchBufferLayout;
            inst fn Reserve(_cordl_size: u32) -> u32;
        }
    }
}
