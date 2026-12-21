use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+Internal+CopyColorPass")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal.Internal", "CopyColorPass", feature = "UnityEngine+Rendering+Universal+Internal+CopyColorPass")]
    class CopyColorPass: crate::UnityEngine::Rendering::Universal::ScriptableRenderPass, fields_at = 0x5c {
        fields {
            pub m_SampleOffsetShaderHandle: i32,
            pub m_SamplingMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub m_DownsamplingMethod: crate::UnityEngine::Rendering::Universal::Downsampling,
            pub m_CopyColorMaterial: __il::Gc<crate::UnityEngine::Material>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+Internal+CopyColorPass+PassData")]
            pub PassData = crate::UnityEngine::Rendering::Universal::Internal::CopyColorPass_PassData;
        }
        methods {
            inst fn AddDownsampleAndCopyColorRenderPass(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, destination: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, source: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, useProceduralBlit: bool, passName: __il::Gc<__il::Il2CppString>);
            static fn ConfigureDescriptor(downsamplingMethod: crate::UnityEngine::Rendering::Universal::Downsampling, descriptor: __il::ByRefMut<crate::UnityEngine::RenderTextureDescriptor>, filterMode: __il::ByRefMut<crate::UnityEngine::FilterMode>);
            virtual(9) fn Execute(context: crate::UnityEngine::Rendering::ScriptableRenderContext, renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>);
            static fn ExecutePass(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, passData: __il::Gc<crate::UnityEngine::Rendering::Universal::Internal::CopyColorPass_PassData>, source: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, useDrawProceduralBlit: bool);
            ctor fn New(evt: crate::UnityEngine::Rendering::Universal::RenderPassEvent, samplingMaterial: __il::Gc<crate::UnityEngine::Material>, copyColorMaterial: __il::Gc<crate::UnityEngine::Material>, customPassName: __il::Gc<__il::Il2CppString>);
            virtual(6) fn OnCameraSetup(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>);
            inst fn Render(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>, destination: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, source: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, downsampling: crate::UnityEngine::Rendering::Universal::Downsampling) -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle;
            inst fn RenderInternal(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, destination: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, source: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, useProceduralBlit: bool);
            inst fn RenderToExistingTexture(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>, destination: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, source: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, downsampling: crate::UnityEngine::Rendering::Universal::Downsampling);
            inst fn Setup_RTHandle_RTHandle1(source: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, destination: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, downsampling: crate::UnityEngine::Rendering::Universal::Downsampling) = "Setup";
            inst fn Setup_RenderTargetIdentifier_RenderTargetHandle0(source: crate::UnityEngine::Rendering::RenderTargetIdentifier, destination: crate::UnityEngine::Rendering::Universal::RenderTargetHandle, downsampling: crate::UnityEngine::Rendering::Universal::Downsampling) = "Setup";
            inst fn _ctor(evt: crate::UnityEngine::Rendering::Universal::RenderPassEvent, samplingMaterial: __il::Gc<crate::UnityEngine::Material>, copyColorMaterial: __il::Gc<crate::UnityEngine::Material>, customPassName: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+Internal+CopyColorPass+PassData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal.Internal", "CopyColorPass/PassData", feature = "UnityEngine+Rendering+Universal+Internal+CopyColorPass+PassData")]
    class CopyColorPass_PassData: __il::Il2CppObject {
        fields {
            pub source: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub destination: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub useProceduralBlit: bool,
            pub samplingMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub copyColorMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub downsamplingMethod: crate::UnityEngine::Rendering::Universal::Downsampling,
            pub sampleOffsetShaderHandle: i32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
