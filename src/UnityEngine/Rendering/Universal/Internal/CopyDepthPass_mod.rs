use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+Internal+CopyDepthPass")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal.Internal", "CopyDepthPass", feature = "UnityEngine+Rendering+Universal+Internal+CopyDepthPass")]
    class CopyDepthPass: crate::UnityEngine::Rendering::Universal::ScriptableRenderPass {
        fields {
            pub _source_k__BackingField: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub _destination_k__BackingField: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub _MssaSamples_k__BackingField: i32,
            pub _CopyToDepth_k__BackingField: bool,
            pub _CopyToDepthXR_k__BackingField: bool,
            pub _CopyToBackbuffer_k__BackingField: bool,
            pub m_CopyDepthMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub m_CopyResolvedDepth: bool,
            pub m_ShouldClear: bool,
            pub m_PassData: __il::Gc<crate::UnityEngine::Rendering::Universal::Internal::CopyDepthPass_PassData>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+Internal+CopyDepthPass+PassData")]
            pub PassData = crate::UnityEngine::Rendering::Universal::Internal::CopyDepthPass_PassData;
            #[cfg(feature = "UnityEngine+Rendering+Universal+Internal+CopyDepthPass+ShaderConstants")]
            pub ShaderConstants = crate::UnityEngine::Rendering::Universal::Internal::CopyDepthPass_ShaderConstants;
        }
        methods {
            inst fn Dispose();
            virtual(10) fn Execute(context: crate::UnityEngine::Rendering::ScriptableRenderContext, renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>);
            static fn ExecutePass(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, passData: __il::Gc<crate::UnityEngine::Rendering::Universal::Internal::CopyDepthPass_PassData>, source: __il::Gc<crate::UnityEngine::Rendering::RTHandle>);
            ctor fn New(evt: crate::UnityEngine::Rendering::Universal::RenderPassEvent, copyDepthShader: __il::Gc<crate::UnityEngine::Shader>, shouldClear: bool, copyToDepth: bool, copyResolvedDepth: bool, customPassName: __il::Gc<__il::Il2CppString>);
            virtual(8) fn OnCameraCleanup(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>);
            virtual(6) fn OnCameraSetup(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>);
            inst fn Render_ContextContainer_TextureHandle__cordl_bool_Il2CppString0(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>, destination: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, source: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, bindAsCameraDepth: bool, passName: __il::Gc<__il::Il2CppString>) = "Render";
            inst fn Render_TextureHandle_UniversalResourceData_UniversalCameraData__cordl_bool_Il2CppString1(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, destination: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, source: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, resourceData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalResourceData>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, bindAsCameraDepth: bool, passName: __il::Gc<__il::Il2CppString>) = "Render";
            inst fn Setup(source: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, destination: __il::Gc<crate::UnityEngine::Rendering::RTHandle>);
            inst fn _ctor(evt: crate::UnityEngine::Rendering::Universal::RenderPassEvent, copyDepthShader: __il::Gc<crate::UnityEngine::Shader>, shouldClear: bool, copyToDepth: bool, copyResolvedDepth: bool, customPassName: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_CopyToBackbuffer() -> bool;
            inst fn get_CopyToDepth() -> bool;
            inst fn get_CopyToDepthXR() -> bool;
            inst fn get_MssaSamples() -> i32;
            inst fn get_destination() -> __il::Gc<crate::UnityEngine::Rendering::RTHandle>;
            inst fn get_source() -> __il::Gc<crate::UnityEngine::Rendering::RTHandle>;
            inst fn set_CopyToBackbuffer(value: bool);
            inst fn set_CopyToDepth(value: bool);
            inst fn set_CopyToDepthXR(value: bool);
            inst fn set_MssaSamples(value: i32);
            inst fn set_destination(value: __il::Gc<crate::UnityEngine::Rendering::RTHandle>);
            inst fn set_source(value: __il::Gc<crate::UnityEngine::Rendering::RTHandle>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+Internal+CopyDepthPass+PassData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal.Internal", "CopyDepthPass/PassData", feature = "UnityEngine+Rendering+Universal+Internal+CopyDepthPass+PassData")]
    class CopyDepthPass_PassData: __il::Il2CppObject {
        fields {
            pub source: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>,
            pub copyDepthMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub msaaSamples: i32,
            pub copyResolvedDepth: bool,
            pub copyToDepth: bool,
            pub isDstBackbuffer: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+Internal+CopyDepthPass+ShaderConstants"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal.Internal", "CopyDepthPass/ShaderConstants", feature = "UnityEngine+Rendering+Universal+Internal+CopyDepthPass+ShaderConstants")]
    class CopyDepthPass_ShaderConstants: __il::Il2CppObject {}
}
