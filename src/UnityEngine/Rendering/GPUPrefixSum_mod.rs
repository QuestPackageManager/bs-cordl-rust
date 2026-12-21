use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+GPUPrefixSum")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "GPUPrefixSum", feature = "UnityEngine+Rendering+GPUPrefixSum")]
    struct GPUPrefixSum {
        fields {
            pub resources: crate::UnityEngine::Rendering::GPUPrefixSum_SystemResources,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+GPUPrefixSum+DirectArgs")]
            pub DirectArgs = crate::UnityEngine::Rendering::GPUPrefixSum_DirectArgs;
            #[cfg(feature = "UnityEngine+Rendering+GPUPrefixSum+IndirectDirectArgs")]
            pub IndirectDirectArgs = crate::UnityEngine::Rendering::GPUPrefixSum_IndirectDirectArgs;
            #[cfg(feature = "UnityEngine+Rendering+GPUPrefixSum+LevelOffsets")]
            pub LevelOffsets = crate::UnityEngine::Rendering::GPUPrefixSum_LevelOffsets;
            #[cfg(feature = "UnityEngine+Rendering+GPUPrefixSum+RenderGraphResources")]
            pub RenderGraphResources = crate::UnityEngine::Rendering::GPUPrefixSum_RenderGraphResources;
            #[cfg(feature = "UnityEngine+Rendering+GPUPrefixSum+ShaderDefs")]
            pub ShaderDefs = crate::UnityEngine::Rendering::GPUPrefixSum_ShaderDefs;
            #[cfg(feature = "UnityEngine+Rendering+GPUPrefixSum+ShaderIDs")]
            pub ShaderIDs = crate::UnityEngine::Rendering::GPUPrefixSum_ShaderIDs;
            #[cfg(feature = "UnityEngine+Rendering+GPUPrefixSum+SupportResources")]
            pub SupportResources = crate::UnityEngine::Rendering::GPUPrefixSum_SupportResources;
            #[cfg(feature = "UnityEngine+Rendering+GPUPrefixSum+SystemResources")]
            pub SystemResources = crate::UnityEngine::Rendering::GPUPrefixSum_SystemResources;
        }
        methods {
            inst fn DispatchDirect_CommandBuffer1(cmdBuffer: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, arguments: __il::ByRef<crate::UnityEngine::Rendering::GPUPrefixSum_DirectArgs>) = "DispatchDirect";
            inst fn DispatchDirect_IComputeCommandBuffer0(cmdBuffer: __il::Gc<crate::UnityEngine::Rendering::IComputeCommandBuffer>, arguments: __il::ByRef<crate::UnityEngine::Rendering::GPUPrefixSum_DirectArgs>) = "DispatchDirect";
            inst fn DispatchIndirect_CommandBuffer1(cmdBuffer: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, arguments: __il::ByRef<crate::UnityEngine::Rendering::GPUPrefixSum_IndirectDirectArgs>) = "DispatchIndirect";
            inst fn DispatchIndirect_IComputeCommandBuffer0(cmdBuffer: __il::Gc<crate::UnityEngine::Rendering::IComputeCommandBuffer>, arguments: __il::ByRef<crate::UnityEngine::Rendering::GPUPrefixSum_IndirectDirectArgs>) = "DispatchIndirect";
            inst fn ExecuteCommonIndirect(cmdBuffer: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, inputBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>, supportResources: __il::ByRef<crate::UnityEngine::Rendering::GPUPrefixSum_SupportResources>, isExclusive: bool);
            inst fn PackPrefixSumArgs(a: i32, b: i32, c: i32, d: i32) -> crate::UnityEngine::Vector4;
            inst fn _ctor(resources: crate::UnityEngine::Rendering::GPUPrefixSum_SystemResources) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+GPUPrefixSum+DirectArgs")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "GPUPrefixSum/DirectArgs", feature = "UnityEngine+Rendering+GPUPrefixSum+DirectArgs")]
    struct GPUPrefixSum_DirectArgs {
        fields {
            pub exclusive: bool,
            pub inputCount: i32,
            pub input: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
            pub supportResources: crate::UnityEngine::Rendering::GPUPrefixSum_SupportResources,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+GPUPrefixSum+IndirectDirectArgs")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "GPUPrefixSum/IndirectDirectArgs", feature = "UnityEngine+Rendering+GPUPrefixSum+IndirectDirectArgs")]
    struct GPUPrefixSum_IndirectDirectArgs {
        fields {
            pub exclusive: bool,
            pub inputCountBufferByteOffset: i32,
            pub inputCountBuffer: __il::Gc<crate::UnityEngine::ComputeBuffer>,
            pub input: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
            pub supportResources: crate::UnityEngine::Rendering::GPUPrefixSum_SupportResources,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+GPUPrefixSum+LevelOffsets")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "GPUPrefixSum/LevelOffsets", feature = "UnityEngine+Rendering+GPUPrefixSum+LevelOffsets")]
    struct GPUPrefixSum_LevelOffsets {
        fields {
            pub count: u32,
            pub offset: u32,
            pub parentOffset: u32,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+GPUPrefixSum+RenderGraphResources")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "GPUPrefixSum/RenderGraphResources", feature = "UnityEngine+Rendering+GPUPrefixSum+RenderGraphResources")]
    struct GPUPrefixSum_RenderGraphResources {
        fields {
            pub alignedElementCount: i32,
            pub maxBufferCount: i32,
            pub maxLevelCount: i32,
            pub prefixBuffer0: crate::UnityEngine::Rendering::RenderGraphModule::BufferHandle,
            pub prefixBuffer1: crate::UnityEngine::Rendering::RenderGraphModule::BufferHandle,
            pub totalLevelCountBuffer: crate::UnityEngine::Rendering::RenderGraphModule::BufferHandle,
            pub levelOffsetBuffer: crate::UnityEngine::Rendering::RenderGraphModule::BufferHandle,
            pub indirectDispatchArgsBuffer: crate::UnityEngine::Rendering::RenderGraphModule::BufferHandle,
        }
        methods {
            static fn Create_IBaseRenderGraphBuilder1(newMaxElementCount: i32, renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, builder: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::IBaseRenderGraphBuilder>, outputIsTemp: bool) -> crate::UnityEngine::Rendering::GPUPrefixSum_RenderGraphResources = "Create";
            static fn Create_RenderGraphBuilder0(newMaxElementCount: i32, renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, builder: crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphBuilder, outputIsTemp: bool) -> crate::UnityEngine::Rendering::GPUPrefixSum_RenderGraphResources = "Create";
            inst fn Initialize_IBaseRenderGraphBuilder1(newMaxElementCount: i32, renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, builder: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::IBaseRenderGraphBuilder>, outputIsTemp: bool) = "Initialize";
            inst fn Initialize_RenderGraphBuilder0(newMaxElementCount: i32, renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, builder: crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphBuilder, outputIsTemp: bool) = "Initialize";
            inst fn get_output() -> crate::UnityEngine::Rendering::RenderGraphModule::BufferHandle;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+GPUPrefixSum+ShaderDefs")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "GPUPrefixSum/ShaderDefs", feature = "UnityEngine+Rendering+GPUPrefixSum+ShaderDefs")]
    class GPUPrefixSum_ShaderDefs: __il::Il2CppObject {
        consts {
            ArgsBufferLower: i32 = 8i32;
            ArgsBufferStride: i32 = 16i32;
            ArgsBufferUpper: i32 = 0i32;
            GroupSize: i32 = 128i32;
        }
        methods {
            static fn AlignUpGroup(value: i32) -> i32;
            static fn CalculateTotalBufferSize(maxElementCount: i32, totalSize: __il::ByRefMut<i32>, levelCounts: __il::ByRefMut<i32>);
            static fn DivUpGroup(value: i32) -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+GPUPrefixSum+ShaderIDs")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "GPUPrefixSum/ShaderIDs", feature = "UnityEngine+Rendering+GPUPrefixSum+ShaderIDs")]
    class GPUPrefixSum_ShaderIDs: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+GPUPrefixSum+SupportResources")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "GPUPrefixSum/SupportResources", feature = "UnityEngine+Rendering+GPUPrefixSum+SupportResources")]
    struct GPUPrefixSum_SupportResources {
        fields {
            pub ownsResources: bool,
            pub alignedElementCount: i32,
            pub maxBufferCount: i32,
            pub maxLevelCount: i32,
            pub prefixBuffer0: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
            pub prefixBuffer1: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
            pub totalLevelCountBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
            pub levelOffsetBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
            pub indirectDispatchArgsBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
        }
        methods {
            static fn Create(maxElementCount: i32) -> crate::UnityEngine::Rendering::GPUPrefixSum_SupportResources;
            inst fn Dispose();
            static fn Load(shaderGraphResources: crate::UnityEngine::Rendering::GPUPrefixSum_RenderGraphResources) -> crate::UnityEngine::Rendering::GPUPrefixSum_SupportResources;
            inst fn LoadFromShaderGraph(shaderGraphResources: crate::UnityEngine::Rendering::GPUPrefixSum_RenderGraphResources);
            inst fn Resize(newMaxElementCount: i32);
            static fn _Dispose_g__TryFreeBuffer_15_0(resource: __il::Gc<crate::UnityEngine::GraphicsBuffer>) = "<Dispose>g__TryFreeBuffer|15_0";
            inst fn get_output() -> __il::Gc<crate::UnityEngine::GraphicsBuffer>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+GPUPrefixSum+SystemResources")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "GPUPrefixSum/SystemResources", feature = "UnityEngine+Rendering+GPUPrefixSum+SystemResources")]
    struct GPUPrefixSum_SystemResources {
        fields {
            pub computeAsset: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub kernelCalculateLevelDispatchArgsFromConst: i32,
            pub kernelCalculateLevelDispatchArgsFromBuffer: i32,
            pub kernelPrefixSumOnGroup: i32,
            pub kernelPrefixSumOnGroupExclusive: i32,
            pub kernelPrefixSumNextInput: i32,
            pub kernelPrefixSumResolveParent: i32,
            pub kernelPrefixSumResolveParentExclusive: i32,
        }
        methods {
            inst fn LoadKernels();
        }
    }
}
