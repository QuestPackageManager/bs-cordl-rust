use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+GPUSort")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "GPUSort", feature = "UnityEngine+Rendering+GPUSort")]
    struct GPUSort {
        fields {
            pub m_Keywords: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::LocalKeyword>>,
            pub resources: crate::UnityEngine::Rendering::GPUSort_SystemResources,
        }
        consts {
            kWorkGroupSize: u32 = 1024u32;
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+GPUSort+Args")]
            pub Args = crate::UnityEngine::Rendering::GPUSort_Args;
            #[cfg(feature = "UnityEngine+Rendering+GPUSort+RenderGraphResources")]
            pub RenderGraphResources = crate::UnityEngine::Rendering::GPUSort_RenderGraphResources;
            #[cfg(feature = "UnityEngine+Rendering+GPUSort+Stage")]
            pub Stage = crate::UnityEngine::Rendering::GPUSort_Stage;
            #[cfg(feature = "UnityEngine+Rendering+GPUSort+SupportResources")]
            pub SupportResources = crate::UnityEngine::Rendering::GPUSort_SupportResources;
            #[cfg(feature = "UnityEngine+Rendering+GPUSort+SystemResources")]
            pub SystemResources = crate::UnityEngine::Rendering::GPUSort_SystemResources;
        }
        methods {
            inst fn CopyBuffer(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, src: __il::Gc<crate::UnityEngine::GraphicsBuffer>, dst: __il::Gc<crate::UnityEngine::GraphicsBuffer>);
            inst fn DispatchStage(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, args: crate::UnityEngine::Rendering::GPUSort_Args, h: u32, stage: crate::UnityEngine::Rendering::GPUSort_Stage);
            inst fn Dispatch_CommandBuffer1(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, args: crate::UnityEngine::Rendering::GPUSort_Args) = "Dispatch";
            inst fn Dispatch_IComputeCommandBuffer0(cmd: __il::Gc<crate::UnityEngine::Rendering::IComputeCommandBuffer>, args: crate::UnityEngine::Rendering::GPUSort_Args) = "Dispatch";
            static fn DivRoundUp(x: i32, y: i32) -> i32;
            inst fn _ctor(resources: crate::UnityEngine::Rendering::GPUSort_SystemResources) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+GPUSort+Args")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "GPUSort/Args", feature = "UnityEngine+Rendering+GPUSort+Args")]
    struct GPUSort_Args {
        fields {
            pub count: u32,
            pub maxDepth: u32,
            pub inputKeys: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
            pub inputValues: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
            pub resources: crate::UnityEngine::Rendering::GPUSort_SupportResources,
            pub workGroupCount: i32,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+GPUSort+RenderGraphResources")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "GPUSort/RenderGraphResources", feature = "UnityEngine+Rendering+GPUSort+RenderGraphResources")]
    struct GPUSort_RenderGraphResources {
        fields {
            pub sortBufferKeys: crate::UnityEngine::Rendering::RenderGraphModule::BufferHandle,
            pub sortBufferValues: crate::UnityEngine::Rendering::RenderGraphModule::BufferHandle,
        }
        methods {
            static fn Create_IBaseRenderGraphBuilder1(count: i32, renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, builder: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::IBaseRenderGraphBuilder>) -> crate::UnityEngine::Rendering::GPUSort_RenderGraphResources = "Create";
            static fn Create_RenderGraphBuilder0(count: i32, renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, builder: crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphBuilder) -> crate::UnityEngine::Rendering::GPUSort_RenderGraphResources = "Create";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+GPUSort+Stage")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "GPUSort/Stage")]
    enum GPUSort_Stage: i32 {
        BigDisperse = 3i32,
        BigFlip = 2i32,
        LocalBMS = 0i32,
        LocalDisperse = 1i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+GPUSort+SupportResources")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "GPUSort/SupportResources", feature = "UnityEngine+Rendering+GPUSort+SupportResources")]
    struct GPUSort_SupportResources {
        fields {
            pub sortBufferKeys: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
            pub sortBufferValues: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
        }
        methods {
            inst fn Dispose();
            static fn Load(renderGraphResources: crate::UnityEngine::Rendering::GPUSort_RenderGraphResources) -> crate::UnityEngine::Rendering::GPUSort_SupportResources;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+GPUSort+SystemResources")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "GPUSort/SystemResources", feature = "UnityEngine+Rendering+GPUSort+SystemResources")]
    struct GPUSort_SystemResources {
        fields {
            pub computeAsset: __il::Gc<crate::UnityEngine::ComputeShader>,
        }
    }
}
