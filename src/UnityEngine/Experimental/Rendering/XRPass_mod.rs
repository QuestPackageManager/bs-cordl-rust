use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Experimental+Rendering+XRPass")]
cordl_type! {
    #[il2cpp("UnityEngine.Experimental.Rendering", "XRPass", feature = "UnityEngine+Experimental+Rendering+XRPass")]
    class XRPass: __il::Il2CppObject {
        fields {
            pub m_Views: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Experimental::Rendering::XRView>>,
            pub m_OcclusionMesh: __il::Gc<crate::UnityEngine::Experimental::Rendering::XROcclusionMesh>,
            pub m_VisibleMesh: __il::Gc<crate::UnityEngine::Experimental::Rendering::XRVisibleMesh>,
            pub _copyDepth_k__BackingField: bool,
            pub _hasMotionVectorPass_k__BackingField: bool,
            pub _spaceWarpRightHandedNDC_k__BackingField: bool,
            pub _isLastCameraPass_k__BackingField: bool,
            pub _multipassId_k__BackingField: i32,
            pub _cullingPassId_k__BackingField: i32,
            pub _renderTargetScaledWidth_k__BackingField: i32,
            pub _renderTargetScaledHeight_k__BackingField: i32,
            pub _renderTarget_k__BackingField: crate::UnityEngine::Rendering::RenderTargetIdentifier,
            pub _renderTargetDesc_k__BackingField: crate::UnityEngine::RenderTextureDescriptor,
            pub _motionVectorRenderTarget_k__BackingField: crate::UnityEngine::Rendering::RenderTargetIdentifier,
            pub _motionVectorRenderTargetDesc_k__BackingField: crate::UnityEngine::RenderTextureDescriptor,
            pub _cullingParams_k__BackingField: crate::UnityEngine::Rendering::ScriptableCullingParameters,
            pub _foveatedRenderingInfo_k__BackingField: crate::System::IntPtr,
            pub _occlusionMeshScale_k__BackingField: f32,
        }
        methods {
            inst fn AddView(xrView: crate::UnityEngine::Experimental::Rendering::XRView);
            inst fn ApplyXRViewCenterOffset(center: crate::UnityEngine::Vector2) -> crate::UnityEngine::Vector4;
            inst fn AssignCullingParams(cullingPassId: i32, cullingParams: crate::UnityEngine::Rendering::ScriptableCullingParameters);
            inst fn AssignView(viewId: i32, xrView: crate::UnityEngine::Experimental::Rendering::XRView);
            static fn CreateDefault(createInfo: crate::UnityEngine::Experimental::Rendering::XRPassCreateInfo) -> __il::Gc<crate::UnityEngine::Experimental::Rendering::XRPass>;
            inst fn GetOcclusionMesh(viewIndex: i32) -> __il::Gc<crate::UnityEngine::Mesh>;
            inst fn GetPrevViewMatrix(viewIndex: i32) -> crate::UnityEngine::Matrix4x4;
            inst fn GetPrevViewValid(viewIndex: i32) -> bool;
            inst fn GetProjMatrix(viewIndex: i32) -> crate::UnityEngine::Matrix4x4;
            inst fn GetTextureArraySlice(viewIndex: i32) -> i32;
            inst fn GetViewMatrix(viewIndex: i32) -> crate::UnityEngine::Matrix4x4;
            inst fn GetViewport(viewIndex: i32) -> crate::UnityEngine::Rect;
            inst fn GetVisibleMesh(viewIndex: i32) -> __il::Gc<crate::UnityEngine::Mesh>;
            inst fn InitBase(createInfo: crate::UnityEngine::Experimental::Rendering::XRPassCreateInfo);
            ctor fn New();
            virtual(4) fn Release();
            inst fn RenderDebugXRViewsFrustum();
            inst fn RenderOcclusionMesh_CommandBuffer0(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, renderIntoTexture: bool) = "RenderOcclusionMesh";
            inst fn RenderOcclusionMesh_RasterCommandBuffer1(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, renderIntoTexture: bool) = "RenderOcclusionMesh";
            inst fn RenderVisibleMeshCustomMaterial_CommandBuffer1(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, occlusionMeshScale: f32, material: __il::Gc<crate::UnityEngine::Material>, materialBlock: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>, shaderPass: i32, renderIntoTexture: bool) = "RenderVisibleMeshCustomMaterial";
            inst fn RenderVisibleMeshCustomMaterial_RasterCommandBuffer0(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, occlusionMeshScale: f32, material: __il::Gc<crate::UnityEngine::Material>, materialBlock: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>, shaderPass: i32, renderIntoTexture: bool) = "RenderVisibleMeshCustomMaterial";
            inst fn StartSinglePass_CommandBuffer0(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>) = "StartSinglePass";
            inst fn StartSinglePass_IRasterCommandBuffer1(cmd: __il::Gc<crate::UnityEngine::Rendering::IRasterCommandBuffer>) = "StartSinglePass";
            inst fn StopSinglePass_BaseCommandBuffer1(cmd: __il::Gc<crate::UnityEngine::Rendering::BaseCommandBuffer>) = "StopSinglePass";
            inst fn StopSinglePass_CommandBuffer0(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>) = "StopSinglePass";
            inst fn UpdateCombinedOcclusionMesh();
            inst fn _ctor() = ".ctor";
            inst fn get_copyDepth() -> bool;
            inst fn get_cullingParams() -> crate::UnityEngine::Rendering::ScriptableCullingParameters;
            inst fn get_cullingPassId() -> i32;
            inst fn get_enabled() -> bool;
            inst fn get_foveatedRenderingInfo() -> crate::System::IntPtr;
            inst fn get_hasMotionVectorPass() -> bool;
            inst fn get_hasValidOcclusionMesh() -> bool;
            inst fn get_hasValidVisibleMesh() -> bool;
            inst fn get_hdrDisplayOutputColorGamut() -> crate::UnityEngine::ColorGamut;
            inst fn get_hdrDisplayOutputInformation() -> crate::UnityEngine::Rendering::HDROutputUtils_HDRDisplayInformation;
            inst fn get_isFirstCameraPass() -> bool;
            inst fn get_isHDRDisplayOutputActive() -> bool;
            inst fn get_isLastCameraPass() -> bool;
            inst fn get_motionVectorRenderTarget() -> crate::UnityEngine::Rendering::RenderTargetIdentifier;
            inst fn get_motionVectorRenderTargetDesc() -> crate::UnityEngine::RenderTextureDescriptor;
            inst fn get_multipassId() -> i32;
            inst fn get_occlusionMeshScale() -> f32;
            inst fn get_renderTarget() -> crate::UnityEngine::Rendering::RenderTargetIdentifier;
            inst fn get_renderTargetDesc() -> crate::UnityEngine::RenderTextureDescriptor;
            inst fn get_renderTargetScaledHeight() -> i32;
            inst fn get_renderTargetScaledWidth() -> i32;
            inst fn get_singlePassEnabled() -> bool;
            inst fn get_spaceWarpRightHandedNDC() -> bool;
            inst fn get_supportsFoveatedRendering() -> bool;
            inst fn get_viewCount() -> i32;
            inst fn set_copyDepth(value: bool);
            inst fn set_cullingParams(value: crate::UnityEngine::Rendering::ScriptableCullingParameters);
            inst fn set_cullingPassId(value: i32);
            inst fn set_foveatedRenderingInfo(value: crate::System::IntPtr);
            inst fn set_hasMotionVectorPass(value: bool);
            inst fn set_isLastCameraPass(value: bool);
            inst fn set_motionVectorRenderTarget(value: crate::UnityEngine::Rendering::RenderTargetIdentifier);
            inst fn set_motionVectorRenderTargetDesc(value: crate::UnityEngine::RenderTextureDescriptor);
            inst fn set_multipassId(value: i32);
            inst fn set_occlusionMeshScale(value: f32);
            inst fn set_renderTarget(value: crate::UnityEngine::Rendering::RenderTargetIdentifier);
            inst fn set_renderTargetDesc(value: crate::UnityEngine::RenderTextureDescriptor);
            inst fn set_renderTargetScaledHeight(value: i32);
            inst fn set_renderTargetScaledWidth(value: i32);
            inst fn set_spaceWarpRightHandedNDC(value: bool);
        }
    }
}
