use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+CommandBufferHelpers")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "CommandBufferHelpers", feature = "UnityEngine+Rendering+CommandBufferHelpers")]
    struct CommandBufferHelpers, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        methods {
            static fn GetComputeCommandBuffer(baseBuffer: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>) -> __il::Gc<crate::UnityEngine::Rendering::ComputeCommandBuffer>;
            static fn GetNativeCommandBuffer(baseBuffer: __il::Gc<crate::UnityEngine::Rendering::UnsafeCommandBuffer>) -> __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>;
            static fn GetRasterCommandBuffer(baseBuffer: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>) -> __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>;
            static fn GetUnsafeCommandBuffer(baseBuffer: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>) -> __il::Gc<crate::UnityEngine::Rendering::UnsafeCommandBuffer>;
            static fn VFXManager_ProcessCameraCommand(cam: __il::Gc<crate::UnityEngine::Camera>, cmd: __il::Gc<crate::UnityEngine::Rendering::UnsafeCommandBuffer>, camXRSettings: crate::UnityEngine::VFX::VFXCameraXRSettings, results: crate::UnityEngine::Rendering::CullingResults);
        }
    }
}
