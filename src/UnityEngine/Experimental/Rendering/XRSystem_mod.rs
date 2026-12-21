use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Experimental+Rendering+XRSystem")]
cordl_type! {
    #[il2cpp("UnityEngine.Experimental.Rendering", "XRSystem", feature = "UnityEngine+Experimental+Rendering+XRSystem")]
    class XRSystem: __il::Il2CppObject {
        methods {
            static fn BuildPass(xrRenderPass: crate::UnityEngine::XR::XRDisplaySubsystem_XRRenderPass, cullingParameters: crate::UnityEngine::Rendering::ScriptableCullingParameters, layout: __il::Gc<crate::UnityEngine::Experimental::Rendering::XRLayout>, isLastPass: bool) -> crate::UnityEngine::Experimental::Rendering::XRPassCreateInfo;
            static fn BuildView(renderPass: crate::UnityEngine::XR::XRDisplaySubsystem_XRRenderPass, renderParameter: crate::UnityEngine::XR::XRDisplaySubsystem_XRRenderParameter) -> crate::UnityEngine::Experimental::Rendering::XRView;
            static fn CanUseSinglePass(camera: __il::Gc<crate::UnityEngine::Camera>, renderPass: crate::UnityEngine::XR::XRDisplaySubsystem_XRRenderPass) -> bool;
            static fn CreateDefaultLayout(camera: __il::Gc<crate::UnityEngine::Camera>, layout: __il::Gc<crate::UnityEngine::Experimental::Rendering::XRLayout>);
            static fn Dispose();
            static fn EndLayout();
            static fn GetActiveDisplay() -> __il::Gc<__il::Il2CppObject>;
            static fn GetDisplayMSAASamples() -> crate::UnityEngine::Rendering::MSAASamples;
            static fn GetDynamicResolutionScale() -> f32;
            static fn GetMirrorViewMode() -> i32;
            static fn GetOcclusionMeshScale() -> f32;
            static fn GetRenderViewportScale() -> f32;
            static fn GetUseVisibilityMesh() -> bool;
            static fn Initialize(passAllocator: __il::Gc<crate::System::Func_2<crate::UnityEngine::Experimental::Rendering::XRPassCreateInfo, __il::Gc<crate::UnityEngine::Experimental::Rendering::XRPass>>>, occlusionMeshPS: __il::Gc<crate::UnityEngine::Shader>, mirrorViewPS: __il::Gc<crate::UnityEngine::Shader>);
            static fn NewLayout() -> __il::Gc<crate::UnityEngine::Experimental::Rendering::XRLayout>;
            static fn ReconfigurePass(xrPass: __il::Gc<crate::UnityEngine::Experimental::Rendering::XRPass>, camera: __il::Gc<crate::UnityEngine::Camera>);
            static fn RefreshDeviceInfo();
            static fn RenderMirrorView(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, camera: __il::Gc<crate::UnityEngine::Camera>);
            static fn ScaleTextureHeightForXR(texture: __il::Gc<crate::UnityEngine::RenderTexture>) -> i32;
            static fn ScaleTextureWidthForXR(texture: __il::Gc<crate::UnityEngine::RenderTexture>) -> i32;
            static fn SetDisplayMSAASamples(msaaSamples: crate::UnityEngine::Rendering::MSAASamples);
            static fn SetDisplayZRange(zNear: f32, zFar: f32);
            static fn SetLayoutOverride(action: __il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::Experimental::Rendering::XRLayout>, __il::Gc<crate::UnityEngine::Camera>>>);
            static fn SetMirrorViewMode(mirrorBlitMode: i32);
            static fn SetOcclusionMeshScale(occlusionMeshScale: f32);
            static fn SetRenderScale(renderScale: f32);
            static fn SetUseVisibilityMesh(useVisibilityMesh: bool);
            static fn XRSystemInit();
            static fn XrRenderTextureDescToUnityRenderTextureDesc(xrDesc: crate::UnityEngine::RenderTextureDescriptor) -> crate::UnityEngine::RenderTextureDescriptor;
            static fn _CreateDefaultLayout_g__AddViewToPass_50_0(xrPass: __il::Gc<crate::UnityEngine::Experimental::Rendering::XRPass>, renderPass: crate::UnityEngine::XR::XRDisplaySubsystem_XRRenderPass, renderParamIndex: i32, arg3: __il::ByRefMut<__il::ValueTypePadding<8>>) = "<CreateDefaultLayout>g__AddViewToPass|50_0";
            static fn get_displayActive() -> bool;
            static fn get_dumpDebugInfo() -> bool;
            static fn get_foveatedRenderingCaps() -> crate::UnityEngine::Rendering::FoveatedRenderingCaps;
            static fn get_isHDRDisplayOutputActive() -> bool;
            static fn get_singlePassAllowed() -> bool;
            static fn set_dumpDebugInfo(value: bool);
            static fn set_foveatedRenderingCaps(value: crate::UnityEngine::Rendering::FoveatedRenderingCaps);
            static fn set_singlePassAllowed(value: bool);
        }
    }
}
