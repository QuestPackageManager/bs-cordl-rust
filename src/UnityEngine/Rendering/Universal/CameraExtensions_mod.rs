use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+CameraExtensions")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "CameraExtensions", feature = "UnityEngine+Rendering+Universal+CameraExtensions")]
    class CameraExtensions: __il::Il2CppObject {
        methods {
            static fn DestroyVolumeStack_Camera0(camera: __il::Gc<crate::UnityEngine::Camera>) = "DestroyVolumeStack";
            static fn DestroyVolumeStack_UniversalAdditionalCameraData1(camera: __il::Gc<crate::UnityEngine::Camera>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalAdditionalCameraData>) = "DestroyVolumeStack";
            static fn GetUniversalAdditionalCameraData(camera: __il::Gc<crate::UnityEngine::Camera>) -> __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalAdditionalCameraData>;
            static fn GetVolumeFrameworkUpdateMode(camera: __il::Gc<crate::UnityEngine::Camera>) -> crate::UnityEngine::Rendering::Universal::VolumeFrameworkUpdateMode;
            static fn GetVolumeLayerMaskAndTrigger(camera: __il::Gc<crate::UnityEngine::Camera>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalAdditionalCameraData>, layerMask: __il::ByRefMut<crate::UnityEngine::LayerMask>, trigger: __il::ByRefMut<__il::Gc<crate::UnityEngine::Transform>>);
            static fn SetVolumeFrameworkUpdateMode(camera: __il::Gc<crate::UnityEngine::Camera>, mode: crate::UnityEngine::Rendering::Universal::VolumeFrameworkUpdateMode);
            static fn UpdateVolumeStack_Camera0(camera: __il::Gc<crate::UnityEngine::Camera>) = "UpdateVolumeStack";
            static fn UpdateVolumeStack_UniversalAdditionalCameraData1(camera: __il::Gc<crate::UnityEngine::Camera>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalAdditionalCameraData>) = "UpdateVolumeStack";
        }
    }
}
