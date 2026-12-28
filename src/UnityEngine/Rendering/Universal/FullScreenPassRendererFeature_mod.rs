use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+FullScreenPassRendererFeature")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "FullScreenPassRendererFeature", feature = "UnityEngine+Rendering+Universal+FullScreenPassRendererFeature")]
    class FullScreenPassRendererFeature: crate::UnityEngine::Rendering::Universal::ScriptableRendererFeature, fields_at = 0x1c, marker = UnityObject {
        implements {
            crate::UnityEngine::ISerializationCallbackReceiver,
        }
        fields {
            pub injectionPoint: crate::UnityEngine::Rendering::Universal::FullScreenPassRendererFeature_InjectionPoint,
            pub fetchColorBuffer: bool,
            pub requirements: crate::UnityEngine::Rendering::Universal::ScriptableRenderPassInput,
            pub passMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub passIndex: i32,
            pub bindDepthStencilAttachment: bool,
            pub m_FullScreenPass: __il::Gc<crate::UnityEngine::Rendering::Universal::FullScreenPassRendererFeature_FullScreenRenderPass>,
            pub m_Version: crate::UnityEngine::Rendering::Universal::FullScreenPassRendererFeature_Version,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+FullScreenPassRendererFeature+FullScreenRenderPass")]
            pub FullScreenRenderPass = crate::UnityEngine::Rendering::Universal::FullScreenPassRendererFeature_FullScreenRenderPass;
            #[cfg(feature = "UnityEngine+Rendering+Universal+FullScreenPassRendererFeature+InjectionPoint")]
            pub InjectionPoint = crate::UnityEngine::Rendering::Universal::FullScreenPassRendererFeature_InjectionPoint;
            #[cfg(feature = "UnityEngine+Rendering+Universal+FullScreenPassRendererFeature+Version")]
            pub Version = crate::UnityEngine::Rendering::Universal::FullScreenPassRendererFeature_Version;
        }
        methods {
            virtual(9) fn AddRenderPasses(renderer: __il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRenderer>, renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>);
            virtual(7) fn Create();
            ctor fn New();
            virtual(10) fn RequireRenderingLayers(isDeferred: bool, needsGBufferAccurateNormals: bool, atEvent: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingLayerUtils_Event>, maskSize: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingLayerUtils_MaskSize>) -> bool;
            inst fn UnityEngine_ISerializationCallbackReceiver_OnAfterDeserialize() = "UnityEngine.ISerializationCallbackReceiver.OnAfterDeserialize";
            inst fn UnityEngine_ISerializationCallbackReceiver_OnBeforeSerialize() = "UnityEngine.ISerializationCallbackReceiver.OnBeforeSerialize";
            inst fn UpgradeIfNeeded();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+FullScreenPassRendererFeature+FullScreenRenderPass"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "FullScreenPassRendererFeature/FullScreenRenderPass", feature = "UnityEngine+Rendering+Universal+FullScreenPassRendererFeature+FullScreenRenderPass")]
    class FullScreenPassRendererFeature_FullScreenRenderPass: crate::UnityEngine::Rendering::Universal::ScriptableRenderPass {
        fields {
            pub m_Material: __il::Gc<crate::UnityEngine::Material>,
            pub m_PassIndex: i32,
            pub m_FetchActiveColor: bool,
            pub m_BindDepthStencilAttachment: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+FullScreenPassRendererFeature+FullScreenRenderPass+CopyPassData")]
            pub CopyPassData = crate::UnityEngine::Rendering::Universal::FullScreenPassRendererFeature_FullScreenRenderPass_CopyPassData;
            #[cfg(feature = "UnityEngine+Rendering+Universal+FullScreenPassRendererFeature+FullScreenRenderPass+MainPassData")]
            pub MainPassData = crate::UnityEngine::Rendering::Universal::FullScreenPassRendererFeature_FullScreenRenderPass_MainPassData;
        }
        methods {
            inst fn AddCopyPassRenderPassFullscreen(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, source: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, destination: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle);
            inst fn AddFullscreenRenderPassInputPass(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, resourcesData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalResourceData>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, source: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, destination: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle);
            static fn ExecuteCopyColorPass(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, sourceTexture: __il::Gc<crate::UnityEngine::Rendering::RTHandle>);
            static fn ExecuteMainPass(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, sourceTexture: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, material: __il::Gc<crate::UnityEngine::Material>, passIndex: i32);
            ctor fn New(passName: __il::Gc<__il::Il2CppString>);
            inst fn ReAllocate(desc: crate::UnityEngine::RenderTextureDescriptor);
            virtual(11) fn RecordRenderGraph(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>);
            inst fn SetupMembers(material: __il::Gc<crate::UnityEngine::Material>, passIndex: i32, fetchActiveColor: bool, bindDepthStencilAttachment: bool);
            inst fn _ctor(passName: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+FullScreenPassRendererFeature+FullScreenRenderPass+CopyPassData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "FullScreenPassRendererFeature/FullScreenRenderPass/CopyPassData", feature = "UnityEngine+Rendering+Universal+FullScreenPassRendererFeature+FullScreenRenderPass+CopyPassData")]
    class FullScreenPassRendererFeature_FullScreenRenderPass_CopyPassData: __il::Il2CppObject {
        fields {
            pub inputTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+FullScreenPassRendererFeature+FullScreenRenderPass+MainPassData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "FullScreenPassRendererFeature/FullScreenRenderPass/MainPassData", feature = "UnityEngine+Rendering+Universal+FullScreenPassRendererFeature+FullScreenRenderPass+MainPassData")]
    class FullScreenPassRendererFeature_FullScreenRenderPass_MainPassData: __il::Il2CppObject {
        fields {
            pub material: __il::Gc<crate::UnityEngine::Material>,
            pub passIndex: i32,
            pub inputTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+FullScreenPassRendererFeature+InjectionPoint"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "FullScreenPassRendererFeature/InjectionPoint")]
    enum FullScreenPassRendererFeature_InjectionPoint: i32 {
        BeforeRenderingTransparents = 450i32,
        BeforeRenderingPostProcessing = 550i32,
        AfterRenderingPostProcessing = 600i32,
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+FullScreenPassRendererFeature+Version"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "FullScreenPassRendererFeature/Version")]
    enum FullScreenPassRendererFeature_Version: i32 {
        Initial = 0i32,
        AddFetchColorBufferCheckbox = 1i32,
        Count = 2i32,
        Uninitialised = -1i32,
        ;
        Latest = AddFetchColorBufferCheckbox,
    }
}
