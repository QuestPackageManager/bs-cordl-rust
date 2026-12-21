use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+ScreenSpaceShadows")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ScreenSpaceShadows", feature = "UnityEngine+Rendering+Universal+ScreenSpaceShadows")]
    class ScreenSpaceShadows: crate::UnityEngine::Rendering::Universal::ScriptableRendererFeature {
        fields {
            pub m_Shader: __il::Gc<crate::UnityEngine::Shader>,
            pub m_Settings: __il::Gc<crate::UnityEngine::Rendering::Universal::ScreenSpaceShadowsSettings>,
            pub m_Material: __il::Gc<crate::UnityEngine::Material>,
            pub m_SSShadowsPass: __il::Gc<crate::UnityEngine::Rendering::Universal::ScreenSpaceShadows_ScreenSpaceShadowsPass>,
            pub m_SSShadowsPostPass: __il::Gc<crate::UnityEngine::Rendering::Universal::ScreenSpaceShadows_ScreenSpaceShadowsPostPass>,
        }
        consts {
            k_ShaderName: &'static str = "Hidden/Universal Render Pipeline/ScreenSpaceShadows";
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+ScreenSpaceShadows+ScreenSpaceShadowsPass")]
            pub ScreenSpaceShadowsPass = crate::UnityEngine::Rendering::Universal::ScreenSpaceShadows_ScreenSpaceShadowsPass;
            #[cfg(feature = "UnityEngine+Rendering+Universal+ScreenSpaceShadows+ScreenSpaceShadowsPostPass")]
            pub ScreenSpaceShadowsPostPass = crate::UnityEngine::Rendering::Universal::ScreenSpaceShadows_ScreenSpaceShadowsPostPass;
        }
        methods {
            virtual(7) fn AddRenderPasses(renderer: __il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRenderer>, renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>);
            virtual(5) fn Create();
            virtual(11) fn Dispose(disposing: bool);
            inst fn LoadMaterial() -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+ScreenSpaceShadows+ScreenSpaceShadowsPass"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ScreenSpaceShadows/ScreenSpaceShadowsPass", feature = "UnityEngine+Rendering+Universal+ScreenSpaceShadows+ScreenSpaceShadowsPass")]
    class ScreenSpaceShadows_ScreenSpaceShadowsPass: crate::UnityEngine::Rendering::Universal::ScriptableRenderPass {
        fields {
            pub m_Material: __il::Gc<crate::UnityEngine::Material>,
            pub m_CurrentSettings: __il::Gc<crate::UnityEngine::Rendering::Universal::ScreenSpaceShadowsSettings>,
            pub m_RenderTarget: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub m_ScreenSpaceShadowmapTextureID: i32,
            pub m_PassData: __il::Gc<crate::UnityEngine::Rendering::Universal::ScreenSpaceShadows_ScreenSpaceShadowsPass_PassData>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+ScreenSpaceShadows+ScreenSpaceShadowsPass+PassData")]
            pub PassData = crate::UnityEngine::Rendering::Universal::ScreenSpaceShadows_ScreenSpaceShadowsPass_PassData;
        }
        methods {
            inst fn Dispose();
            virtual(10) fn Execute(context: crate::UnityEngine::Rendering::ScriptableRenderContext, renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>);
            static fn ExecutePass(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, data: __il::Gc<crate::UnityEngine::Rendering::Universal::ScreenSpaceShadows_ScreenSpaceShadowsPass_PassData>, target: __il::Gc<crate::UnityEngine::Rendering::RTHandle>);
            inst fn InitPassData(passData: __il::ByRefMut<__il::Gc<crate::UnityEngine::Rendering::Universal::ScreenSpaceShadows_ScreenSpaceShadowsPass_PassData>>);
            ctor fn New();
            virtual(6) fn OnCameraSetup(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>);
            virtual(11) fn RecordRenderGraph(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>);
            inst fn Setup(featureSettings: __il::Gc<crate::UnityEngine::Rendering::Universal::ScreenSpaceShadowsSettings>, material: __il::Gc<crate::UnityEngine::Material>) -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+ScreenSpaceShadows+ScreenSpaceShadowsPass+PassData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ScreenSpaceShadows/ScreenSpaceShadowsPass/PassData", feature = "UnityEngine+Rendering+Universal+ScreenSpaceShadows+ScreenSpaceShadowsPass+PassData")]
    class ScreenSpaceShadows_ScreenSpaceShadowsPass_PassData: __il::Il2CppObject {
        fields {
            pub target: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub material: __il::Gc<crate::UnityEngine::Material>,
            pub shadowmapID: i32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+ScreenSpaceShadows+ScreenSpaceShadowsPostPass"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ScreenSpaceShadows/ScreenSpaceShadowsPostPass", feature = "UnityEngine+Rendering+Universal+ScreenSpaceShadows+ScreenSpaceShadowsPostPass")]
    class ScreenSpaceShadows_ScreenSpaceShadowsPostPass: crate::UnityEngine::Rendering::Universal::ScriptableRenderPass {
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+ScreenSpaceShadows+ScreenSpaceShadowsPostPass+PassData")]
            pub PassData = crate::UnityEngine::Rendering::Universal::ScreenSpaceShadows_ScreenSpaceShadowsPostPass_PassData;
        }
        methods {
            virtual(7) fn Configure(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, cameraTextureDescriptor: crate::UnityEngine::RenderTextureDescriptor);
            virtual(10) fn Execute(context: crate::UnityEngine::Rendering::ScriptableRenderContext, renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>);
            static fn ExecutePass(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, shadowData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalShadowData>);
            ctor fn New();
            virtual(11) fn RecordRenderGraph(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+ScreenSpaceShadows+ScreenSpaceShadowsPostPass+PassData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ScreenSpaceShadows/ScreenSpaceShadowsPostPass/PassData", feature = "UnityEngine+Rendering+Universal+ScreenSpaceShadows+ScreenSpaceShadowsPostPass+PassData")]
    class ScreenSpaceShadows_ScreenSpaceShadowsPostPass_PassData: __il::Il2CppObject {
        fields {
            pub pass: __il::Gc<crate::UnityEngine::Rendering::Universal::ScreenSpaceShadows_ScreenSpaceShadowsPostPass>,
            pub shadowData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalShadowData>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
