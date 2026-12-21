use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+XRDepthMotionPass")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "XRDepthMotionPass", feature = "UnityEngine+Rendering+Universal+XRDepthMotionPass")]
    class XRDepthMotionPass: crate::UnityEngine::Rendering::Universal::ScriptableRenderPass {
        fields {
            pub m_XRMotionVectorColor: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub xrMotionVectorColor: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub m_XRMotionVectorDepth: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub xrMotionVectorDepth: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub m_XRSpaceWarpRightHandedNDC: bool,
            pub m_StagingMatrixArray: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Matrix4x4>>,
            pub m_PreviousStagingMatrixArray: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Matrix4x4>>,
            pub m_ViewProjection: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Matrix4x4>>,
            pub m_PreviousViewProjection: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Matrix4x4>>,
            pub m_LastFrameIndex: i32,
            pub m_XRMotionVectorMaterial: __il::Gc<crate::UnityEngine::Material>,
        }
        consts {
            k_MotionOnlyShaderTagIdName: &'static str = "XRMotionVectors";
            k_XRViewCount: i32 = 4i32;
            k_XRViewCountPerPass: i32 = 2i32;
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+XRDepthMotionPass+PassData")]
            pub PassData = crate::UnityEngine::Rendering::Universal::XRDepthMotionPass_PassData;
        }
        methods {
            inst fn Dispose();
            static fn GetObjectMotionDrawingSettings(camera: __il::Gc<crate::UnityEngine::Camera>) -> crate::UnityEngine::Rendering::DrawingSettings;
            inst fn ImportXRMotionColorAndDepth(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>);
            inst fn InitObjectMotionRendererLists(passData: __il::ByRefMut<__il::Gc<crate::UnityEngine::Rendering::Universal::XRDepthMotionPass_PassData>>, cullResults: __il::ByRefMut<crate::UnityEngine::Rendering::CullingResults>, renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, camera: __il::Gc<crate::UnityEngine::Camera>);
            inst fn InitPassData(passData: __il::ByRefMut<__il::Gc<crate::UnityEngine::Rendering::Universal::XRDepthMotionPass_PassData>>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>);
            ctor fn New(evt: crate::UnityEngine::Rendering::Universal::RenderPassEvent, xrMotionVector: __il::Gc<crate::UnityEngine::Shader>);
            inst fn Render(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>);
            inst fn ResetMotionData();
            inst fn Update(cameraData: __il::ByRefMut<__il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>>);
            inst fn _ctor(evt: crate::UnityEngine::Rendering::Universal::RenderPassEvent, xrMotionVector: __il::Gc<crate::UnityEngine::Shader>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+XRDepthMotionPass+PassData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "XRDepthMotionPass/PassData", feature = "UnityEngine+Rendering+Universal+XRDepthMotionPass+PassData")]
    class XRDepthMotionPass_PassData: __il::Il2CppObject {
        fields {
            pub objMotionRendererList: crate::UnityEngine::Rendering::RenderGraphModule::RendererListHandle,
            pub previousViewProjectionStereo: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Matrix4x4>>,
            pub viewProjectionStereo: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Matrix4x4>>,
            pub xrMotionVector: __il::Gc<crate::UnityEngine::Material>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
