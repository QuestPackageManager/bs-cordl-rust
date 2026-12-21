use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+Internal+NormalReconstruction")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal.Internal", "NormalReconstruction", feature = "UnityEngine+Rendering+Universal+Internal+NormalReconstruction")]
    class NormalReconstruction: __il::Il2CppObject {
        methods {
            static fn SetupProperties_CommandBuffer_ByRef0(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, cameraData: __il::ByRef<crate::UnityEngine::Rendering::Universal::CameraData>) = "SetupProperties";
            static fn SetupProperties_CommandBuffer_UniversalCameraData2(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>) = "SetupProperties";
            static fn SetupProperties_RasterCommandBuffer_ByRef1(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, cameraData: __il::ByRef<crate::UnityEngine::Rendering::Universal::CameraData>) = "SetupProperties";
            static fn SetupProperties_RasterCommandBuffer_ByRef3(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, cameraData: __il::ByRef<__il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>>) = "SetupProperties";
        }
    }
}
