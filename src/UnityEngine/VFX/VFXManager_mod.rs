use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+VFXManager")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX", "VFXManager", feature = "UnityEngine+VFX+VFXManager")]
    class VFXManager: __il::Il2CppObject {
        methods {
            static fn Internal_ProcessCameraCommand(cam: __il::Gc<crate::UnityEngine::Camera>, cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, camXRSettings: crate::UnityEngine::VFX::VFXCameraXRSettings, cullResults: crate::System::IntPtr);
            static fn Internal_ProcessCameraCommand_Injected(cam: crate::System::IntPtr, cmd: crate::System::IntPtr, camXRSettings: __il::ByRef<crate::UnityEngine::VFX::VFXCameraXRSettings>, cullResults: crate::System::IntPtr);
            static fn IsCameraBufferNeeded(cam: __il::Gc<crate::UnityEngine::Camera>) -> crate::UnityEngine::VFX::VFXCameraBufferTypes;
            static fn IsCameraBufferNeeded_Injected(cam: crate::System::IntPtr) -> crate::UnityEngine::VFX::VFXCameraBufferTypes;
            static fn ProcessCameraCommand(cam: __il::Gc<crate::UnityEngine::Camera>, cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, camXRSettings: crate::UnityEngine::VFX::VFXCameraXRSettings, results: crate::UnityEngine::Rendering::CullingResults);
            static fn SetCameraBuffer(cam: __il::Gc<crate::UnityEngine::Camera>, _cordl_type: crate::UnityEngine::VFX::VFXCameraBufferTypes, buffer: __il::Gc<crate::UnityEngine::Texture>, x: i32, y: i32, width: i32, height: i32);
            static fn SetCameraBuffer_Injected(cam: crate::System::IntPtr, _cordl_type: crate::UnityEngine::VFX::VFXCameraBufferTypes, buffer: crate::System::IntPtr, x: i32, y: i32, width: i32, height: i32);
        }
    }
}
