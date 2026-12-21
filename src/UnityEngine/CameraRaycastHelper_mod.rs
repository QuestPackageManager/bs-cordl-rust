use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+CameraRaycastHelper")]
cordl_type! {
    #[il2cpp("UnityEngine", "CameraRaycastHelper", feature = "UnityEngine+CameraRaycastHelper")]
    class CameraRaycastHelper: __il::Il2CppObject {
        methods {
            static fn RaycastTry(cam: __il::Gc<crate::UnityEngine::Camera>, ray: crate::UnityEngine::Ray, distance: f32, layerMask: i32) -> __il::Gc<crate::UnityEngine::GameObject>;
            static fn RaycastTry2D(cam: __il::Gc<crate::UnityEngine::Camera>, ray: crate::UnityEngine::Ray, distance: f32, layerMask: i32) -> __il::Gc<crate::UnityEngine::GameObject>;
            static fn RaycastTry2D_Injected(cam: crate::System::IntPtr, ray: __il::ByRef<crate::UnityEngine::Ray>, distance: f32, layerMask: i32) -> crate::System::IntPtr;
            static fn RaycastTry_Injected(cam: crate::System::IntPtr, ray: __il::ByRef<crate::UnityEngine::Ray>, distance: f32, layerMask: i32) -> crate::System::IntPtr;
        }
    }
}
