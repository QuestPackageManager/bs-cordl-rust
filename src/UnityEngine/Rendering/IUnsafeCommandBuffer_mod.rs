use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+IUnsafeCommandBuffer")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "IUnsafeCommandBuffer", feature = "UnityEngine+Rendering+IUnsafeCommandBuffer")]
    interface IUnsafeCommandBuffer {
        implements {
            crate::UnityEngine::Rendering::IBaseCommandBuffer,
            crate::UnityEngine::Rendering::IComputeCommandBuffer,
            crate::UnityEngine::Rendering::IRasterCommandBuffer,
        }
        methods {
            virtual(0) fn Clear();
            virtual(12) fn SetRenderTarget_Il2CppArray_RenderTargetIdentifier11(colors: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderTargetIdentifier>>, depth: crate::UnityEngine::Rendering::RenderTargetIdentifier) = "SetRenderTarget";
            virtual(13) fn SetRenderTarget_Il2CppArray_RenderTargetIdentifier_i32_CubemapFace_i32_12(colors: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderTargetIdentifier>>, depth: crate::UnityEngine::Rendering::RenderTargetIdentifier, mipLevel: i32, cubemapFace: crate::UnityEngine::CubemapFace, depthSlice: i32) = "SetRenderTarget";
            virtual(15) fn SetRenderTarget_RenderTargetBinding14(binding: crate::UnityEngine::Rendering::RenderTargetBinding) = "SetRenderTarget";
            virtual(14) fn SetRenderTarget_RenderTargetBinding_i32_CubemapFace_i32_13(binding: crate::UnityEngine::Rendering::RenderTargetBinding, mipLevel: i32, cubemapFace: crate::UnityEngine::CubemapFace, depthSlice: i32) = "SetRenderTarget";
            virtual(1) fn SetRenderTarget_RenderTargetIdentifier0(rt: crate::UnityEngine::Rendering::RenderTargetIdentifier) = "SetRenderTarget";
            virtual(2) fn SetRenderTarget_RenderTargetIdentifier_RenderBufferLoadAction_RenderBufferStoreAction1(rt: crate::UnityEngine::Rendering::RenderTargetIdentifier, loadAction: crate::UnityEngine::Rendering::RenderBufferLoadAction, storeAction: crate::UnityEngine::Rendering::RenderBufferStoreAction) = "SetRenderTarget";
            virtual(3) fn SetRenderTarget_RenderTargetIdentifier_RenderBufferLoadAction_RenderBufferStoreAction_RenderBufferLoadAction_RenderBufferStoreAction2(rt: crate::UnityEngine::Rendering::RenderTargetIdentifier, colorLoadAction: crate::UnityEngine::Rendering::RenderBufferLoadAction, colorStoreAction: crate::UnityEngine::Rendering::RenderBufferStoreAction, depthLoadAction: crate::UnityEngine::Rendering::RenderBufferLoadAction, depthStoreAction: crate::UnityEngine::Rendering::RenderBufferStoreAction) = "SetRenderTarget";
            virtual(11) fn SetRenderTarget_RenderTargetIdentifier_RenderBufferLoadAction_RenderBufferStoreAction_RenderTargetIdentifier_RenderBufferLoadAction_RenderBufferStoreAction10(color: crate::UnityEngine::Rendering::RenderTargetIdentifier, colorLoadAction: crate::UnityEngine::Rendering::RenderBufferLoadAction, colorStoreAction: crate::UnityEngine::Rendering::RenderBufferStoreAction, depth: crate::UnityEngine::Rendering::RenderTargetIdentifier, depthLoadAction: crate::UnityEngine::Rendering::RenderBufferLoadAction, depthStoreAction: crate::UnityEngine::Rendering::RenderBufferStoreAction) = "SetRenderTarget";
            virtual(7) fn SetRenderTarget_RenderTargetIdentifier_RenderTargetIdentifier6(color: crate::UnityEngine::Rendering::RenderTargetIdentifier, depth: crate::UnityEngine::Rendering::RenderTargetIdentifier) = "SetRenderTarget";
            virtual(8) fn SetRenderTarget_RenderTargetIdentifier_RenderTargetIdentifier_i32_7(color: crate::UnityEngine::Rendering::RenderTargetIdentifier, depth: crate::UnityEngine::Rendering::RenderTargetIdentifier, mipLevel: i32) = "SetRenderTarget";
            virtual(9) fn SetRenderTarget_RenderTargetIdentifier_RenderTargetIdentifier_i32_CubemapFace8(color: crate::UnityEngine::Rendering::RenderTargetIdentifier, depth: crate::UnityEngine::Rendering::RenderTargetIdentifier, mipLevel: i32, cubemapFace: crate::UnityEngine::CubemapFace) = "SetRenderTarget";
            virtual(10) fn SetRenderTarget_RenderTargetIdentifier_RenderTargetIdentifier_i32_CubemapFace_i32_9(color: crate::UnityEngine::Rendering::RenderTargetIdentifier, depth: crate::UnityEngine::Rendering::RenderTargetIdentifier, mipLevel: i32, cubemapFace: crate::UnityEngine::CubemapFace, depthSlice: i32) = "SetRenderTarget";
            virtual(4) fn SetRenderTarget_RenderTargetIdentifier_i32_3(rt: crate::UnityEngine::Rendering::RenderTargetIdentifier, mipLevel: i32) = "SetRenderTarget";
            virtual(5) fn SetRenderTarget_RenderTargetIdentifier_i32_CubemapFace4(rt: crate::UnityEngine::Rendering::RenderTargetIdentifier, mipLevel: i32, cubemapFace: crate::UnityEngine::CubemapFace) = "SetRenderTarget";
            virtual(6) fn SetRenderTarget_RenderTargetIdentifier_i32_CubemapFace_i32_5(rt: crate::UnityEngine::Rendering::RenderTargetIdentifier, mipLevel: i32, cubemapFace: crate::UnityEngine::CubemapFace, depthSlice: i32) = "SetRenderTarget";
        }
    }
}
