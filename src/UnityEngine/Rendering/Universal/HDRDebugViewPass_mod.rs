use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+HDRDebugViewPass")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "HDRDebugViewPass", feature = "UnityEngine+Rendering+Universal+HDRDebugViewPass")]
    class HDRDebugViewPass: crate::UnityEngine::Rendering::Universal::ScriptableRenderPass {
        fields {
            pub m_PassDataCIExy: __il::Gc<crate::UnityEngine::Rendering::Universal::HDRDebugViewPass_PassDataCIExy>,
            pub m_PassDataDebugView: __il::Gc<crate::UnityEngine::Rendering::Universal::HDRDebugViewPass_PassDataDebugView>,
            pub m_CIExyTarget: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub m_PassthroughRT: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub m_material: __il::Gc<crate::UnityEngine::Material>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+HDRDebugViewPass+HDRDebugPassId")]
            pub HDRDebugPassId = crate::UnityEngine::Rendering::Universal::HDRDebugViewPass_HDRDebugPassId;
            #[cfg(feature = "UnityEngine+Rendering+Universal+HDRDebugViewPass+PassDataCIExy")]
            pub PassDataCIExy = crate::UnityEngine::Rendering::Universal::HDRDebugViewPass_PassDataCIExy;
            #[cfg(feature = "UnityEngine+Rendering+Universal+HDRDebugViewPass+PassDataDebugView")]
            pub PassDataDebugView = crate::UnityEngine::Rendering::Universal::HDRDebugViewPass_PassDataDebugView;
            #[cfg(feature = "UnityEngine+Rendering+Universal+HDRDebugViewPass+ShaderConstants")]
            pub ShaderConstants = crate::UnityEngine::Rendering::Universal::HDRDebugViewPass_ShaderConstants;
        }
        methods {
            static fn ConfigureDescriptorForCIEPrepass(descriptor: __il::ByRefMut<crate::UnityEngine::RenderTextureDescriptor>);
            inst fn Dispose();
            virtual(10) fn Execute(context: crate::UnityEngine::Rendering::ScriptableRenderContext, renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>);
            static fn ExecuteCIExyPrepass(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, data: __il::Gc<crate::UnityEngine::Rendering::Universal::HDRDebugViewPass_PassDataCIExy>, sourceTexture: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, xyTarget: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, destTexture: __il::Gc<crate::UnityEngine::Rendering::RTHandle>);
            static fn ExecuteHDRDebugViewFinalPass(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, data: __il::Gc<crate::UnityEngine::Rendering::Universal::HDRDebugViewPass_PassDataDebugView>, sourceTexture: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, destination: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, xyTarget: __il::Gc<crate::UnityEngine::Rendering::RTHandle>);
            inst fn ExecutePass(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, dataCIExy: __il::Gc<crate::UnityEngine::Rendering::Universal::HDRDebugViewPass_PassDataCIExy>, dataDebugView: __il::Gc<crate::UnityEngine::Rendering::Universal::HDRDebugViewPass_PassDataDebugView>, sourceTexture: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, xyTarget: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, destTexture: __il::Gc<crate::UnityEngine::Rendering::RTHandle>);
            static fn GetLuminanceParameters(cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>) -> crate::UnityEngine::Vector4;
            ctor fn New(mat: __il::Gc<crate::UnityEngine::Material>);
            inst fn RenderHDRDebug(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, srcColor: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, overlayUITexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, dstColor: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, hdrDebugMode: crate::UnityEngine::Rendering::Universal::HDRDebugMode);
            inst fn Setup(cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, hdrdebugMode: crate::UnityEngine::Rendering::Universal::HDRDebugMode);
            inst fn _ctor(mat: __il::Gc<crate::UnityEngine::Material>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+HDRDebugViewPass+HDRDebugPassId")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "HDRDebugViewPass/HDRDebugPassId")]
    enum HDRDebugViewPass_HDRDebugPassId: i32 {
        CIExyPrepass = 0i32,
        DebugViewPass = 1i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+HDRDebugViewPass+PassDataCIExy")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "HDRDebugViewPass/PassDataCIExy", feature = "UnityEngine+Rendering+Universal+HDRDebugViewPass+PassDataCIExy")]
    class HDRDebugViewPass_PassDataCIExy: __il::Il2CppObject {
        fields {
            pub material: __il::Gc<crate::UnityEngine::Material>,
            pub luminanceParameters: crate::UnityEngine::Vector4,
            pub srcColor: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub xyBuffer: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub passThrough: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+HDRDebugViewPass+PassDataDebugView")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "HDRDebugViewPass/PassDataDebugView", feature = "UnityEngine+Rendering+Universal+HDRDebugViewPass+PassDataDebugView")]
    class HDRDebugViewPass_PassDataDebugView: __il::Il2CppObject {
        fields {
            pub material: __il::Gc<crate::UnityEngine::Material>,
            pub hdrDebugMode: crate::UnityEngine::Rendering::Universal::HDRDebugMode,
            pub cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>,
            pub luminanceParameters: crate::UnityEngine::Vector4,
            pub overlayUITexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub xyBuffer: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub srcColor: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub dstColor: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+HDRDebugViewPass+ShaderConstants")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "HDRDebugViewPass/ShaderConstants", feature = "UnityEngine+Rendering+Universal+HDRDebugViewPass+ShaderConstants")]
    class HDRDebugViewPass_ShaderConstants: __il::Il2CppObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
