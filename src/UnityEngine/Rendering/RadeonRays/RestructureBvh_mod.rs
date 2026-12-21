use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RadeonRays+RestructureBvh")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RadeonRays", "RestructureBvh", feature = "UnityEngine+Rendering+RadeonRays+RestructureBvh")]
    class RestructureBvh: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub shader: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub kernelInitPrimitiveCounts: i32,
            pub kernelFindTreeletRoots: i32,
            pub kernelRestructure: i32,
            pub kernelPrepareTreeletsDispatchSize: i32,
            pub treeletDispatchIndirectBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
        }
        consts {
            kGroupSize: u32 = 256u32;
            kMaxThreadGroupsPerDispatch: i32 = 65535i32;
            kMinPrimitivesPerTreelet: u32 = 64u32;
            kTrianglesPerGroup: u32 = 2048u32;
            kTrianglesPerThread: u32 = 8u32;
            numIterations: i32 = 3i32;
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+RadeonRays+RestructureBvh+ScratchBufferLayout")]
            pub ScratchBufferLayout = crate::UnityEngine::Rendering::RadeonRays::RestructureBvh_ScratchBufferLayout;
        }
        methods {
            inst fn BindKernelArguments(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, kernel: i32, vertices: __il::Gc<crate::UnityEngine::GraphicsBuffer>, scratch: __il::Gc<crate::UnityEngine::GraphicsBuffer>, result: crate::UnityEngine::Rendering::RadeonRays::BottomLevelLevelAccelStruct);
            inst fn Dispose();
            inst fn Execute(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, vertices: __il::Gc<crate::UnityEngine::GraphicsBuffer>, verticesOffset: i32, vertexStride: u32, triangleCount: u32, scratch: __il::Gc<crate::UnityEngine::GraphicsBuffer>, result: __il::ByRef<crate::UnityEngine::Rendering::RadeonRays::BottomLevelLevelAccelStruct>);
            static fn GetBvhNodeCount(leafCount: u32) -> u32;
            inst fn GetScratchDataSizeInDwords(triangleCount: u32) -> u64;
            ctor fn New(shaders: __il::Gc<crate::UnityEngine::Rendering::RadeonRays::RadeonRaysShaders>);
            inst fn _ctor(shaders: __il::Gc<crate::UnityEngine::Rendering::RadeonRays::RadeonRaysShaders>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RadeonRays+RestructureBvh+ScratchBufferLayout")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RadeonRays", "RestructureBvh/ScratchBufferLayout", feature = "UnityEngine+Rendering+RadeonRays+RestructureBvh+ScratchBufferLayout")]
    struct RestructureBvh_ScratchBufferLayout {
        fields {
            pub LeafParents: u32,
            pub TreeletCount: u32,
            pub TreeletRoots: u32,
            pub PrimitiveCounts: u32,
            pub TotalSize: u32,
        }
        methods {
            static fn Create(triangleCount: u32) -> crate::UnityEngine::Rendering::RadeonRays::RestructureBvh_ScratchBufferLayout;
            inst fn Reserve(_cordl_size: u32) -> u32;
        }
    }
}
