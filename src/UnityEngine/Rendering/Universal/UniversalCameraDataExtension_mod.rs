use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+UniversalCameraDataExtension")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "UniversalCameraDataExtension", feature = "UnityEngine+Rendering+Universal+UniversalCameraDataExtension")]
    class UniversalCameraDataExtension: __il::Il2CppObject {
        methods {
            static fn GetGPUProjectionMatrixRenderGraph(cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, viewIndex: i32) -> crate::UnityEngine::Matrix4x4;
        }
    }
}
