use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+Internal+ColorGradingLutPass")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal.Internal", "ColorGradingLutPass", feature = "UnityEngine+Rendering+Universal+Internal+ColorGradingLutPass")]
    class ColorGradingLutPass: crate::UnityEngine::Rendering::Universal::ScriptableRenderPass {
        fields {
            pub m_LutBuilderLdr: __il::Gc<crate::UnityEngine::Material>,
            pub m_LutBuilderHdr: __il::Gc<crate::UnityEngine::Material>,
            pub m_HdrLutFormat: crate::UnityEngine::Experimental::Rendering::GraphicsFormat,
            pub m_LdrLutFormat: crate::UnityEngine::Experimental::Rendering::GraphicsFormat,
            pub m_PassData: __il::Gc<crate::UnityEngine::Rendering::Universal::Internal::ColorGradingLutPass_PassData>,
            pub m_InternalLut: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub m_AllowColorGradingACESHDR: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+Internal+ColorGradingLutPass+PassData")]
            pub PassData = crate::UnityEngine::Rendering::Universal::Internal::ColorGradingLutPass_PassData;
            #[cfg(feature = "UnityEngine+Rendering+Universal+Internal+ColorGradingLutPass+ShaderConstants")]
            pub ShaderConstants = crate::UnityEngine::Rendering::Universal::Internal::ColorGradingLutPass_ShaderConstants;
        }
        methods {
            inst fn Cleanup();
            inst fn ConfigureDescriptor_ByRef_ByRefMut_ByRefMut0(postProcessingData: __il::ByRef<crate::UnityEngine::Rendering::Universal::PostProcessingData>, descriptor: __il::ByRefMut<crate::UnityEngine::RenderTextureDescriptor>, filterMode: __il::ByRefMut<crate::UnityEngine::FilterMode>) = "ConfigureDescriptor";
            inst fn ConfigureDescriptor_ByRef_ByRefMut_ByRefMut1(postProcessingData: __il::ByRef<__il::Gc<crate::UnityEngine::Rendering::Universal::UniversalPostProcessingData>>, descriptor: __il::ByRefMut<crate::UnityEngine::RenderTextureDescriptor>, filterMode: __il::ByRefMut<crate::UnityEngine::FilterMode>) = "ConfigureDescriptor";
            virtual(10) fn Execute(context: crate::UnityEngine::Rendering::ScriptableRenderContext, renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>);
            static fn ExecutePass(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, passData: __il::Gc<crate::UnityEngine::Rendering::Universal::Internal::ColorGradingLutPass_PassData>, internalLutTarget: __il::Gc<crate::UnityEngine::Rendering::RTHandle>);
            ctor fn New(evt: crate::UnityEngine::Rendering::Universal::RenderPassEvent, data: __il::Gc<crate::UnityEngine::Rendering::Universal::PostProcessData>);
            inst fn Render(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>, internalColorLut: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>);
            inst fn Setup(internalLut: __il::ByRef<__il::Gc<crate::UnityEngine::Rendering::RTHandle>>);
            static fn __ctor_g__Load_7_0(shader: __il::Gc<crate::UnityEngine::Shader>) -> __il::Gc<crate::UnityEngine::Material> = "<.ctor>g__Load|7_0";
            inst fn _ctor(evt: crate::UnityEngine::Rendering::Universal::RenderPassEvent, data: __il::Gc<crate::UnityEngine::Rendering::Universal::PostProcessData>) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+Internal+ColorGradingLutPass+PassData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal.Internal", "ColorGradingLutPass/PassData", feature = "UnityEngine+Rendering+Universal+Internal+ColorGradingLutPass+PassData")]
    class ColorGradingLutPass_PassData: __il::Il2CppObject {
        fields {
            pub cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>,
            pub postProcessingData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalPostProcessingData>,
            pub lutBuilderLdr: __il::Gc<crate::UnityEngine::Material>,
            pub lutBuilderHdr: __il::Gc<crate::UnityEngine::Material>,
            pub allowColorGradingACESHDR: bool,
            pub internalLut: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+Internal+ColorGradingLutPass+ShaderConstants"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal.Internal", "ColorGradingLutPass/ShaderConstants", feature = "UnityEngine+Rendering+Universal+Internal+ColorGradingLutPass+ShaderConstants")]
    class ColorGradingLutPass_ShaderConstants: __il::Il2CppObject {}
}
