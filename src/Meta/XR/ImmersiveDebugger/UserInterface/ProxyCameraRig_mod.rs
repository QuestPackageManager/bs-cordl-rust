use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+UserInterface+ProxyCameraRig")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.UserInterface", "ProxyCameraRig", feature = "Meta+XR+ImmersiveDebugger+UserInterface+ProxyCameraRig")]
    class ProxyCameraRig: __il::Il2CppObject {
        fields {
            pub _Camera_k__BackingField: __il::Gc<crate::UnityEngine::Camera>,
            pub _CameraTransform_k__BackingField: __il::Gc<crate::UnityEngine::Transform>,
            pub _cameraRig: __il::Gc<crate::GlobalNamespace::OVRCameraRig>,
        }
        methods {
            ctor fn New();
            inst fn Refresh() -> bool;
            inst fn SearchForCamera();
            inst fn _ctor() = ".ctor";
            inst fn get_Camera() -> __il::Gc<crate::UnityEngine::Camera>;
            inst fn get_CameraTransform() -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn set_Camera(value: __il::Gc<crate::UnityEngine::Camera>);
            inst fn set_CameraTransform(value: __il::Gc<crate::UnityEngine::Transform>);
        }
    }
}
