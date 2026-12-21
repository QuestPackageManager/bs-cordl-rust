use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FirstPersonFlyingController")]
cordl_type! {
    #[il2cpp("", "FirstPersonFlyingController", feature = "FirstPersonFlyingController")]
    class FirstPersonFlyingController: crate::UnityEngine::MonoBehaviour {
        fields {
            pub _moveSensitivity: f32,
            pub _transform: __il::Gc<crate::UnityEngine::Transform>,
            pub _camera: __il::Gc<crate::UnityEngine::Camera>,
            pub _cameraFov: f32,
            pub _centerAdjust: __il::Gc<crate::GlobalNamespace::VRCenterAdjust>,
            pub _controller0: __il::Gc<crate::GlobalNamespace::VRController>,
            pub _controller1: __il::Gc<crate::GlobalNamespace::VRController>,
            pub _controllerModels: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::GameObject>>>,
            pub _mouseLook: __il::Gc<crate::GlobalNamespace::MouseLook>,
            pub _trackedPoseDriver: __il::Gc<crate::UnityEngine::SpatialTracking::TrackedPoseDriver>,
            pub _cameraTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _originalStereoTargetEyeMask: crate::UnityEngine::StereoTargetEyeMask,
            pub _originalCameraFov: f32,
            pub _overrideDisableMovement: bool,
            pub _pausedController: __il::Gc<crate::GlobalNamespace::PauseController>,
        }
        methods {
            inst fn Inject(camera: __il::Gc<crate::UnityEngine::Camera>, centerAdjust: __il::Gc<crate::GlobalNamespace::VRCenterAdjust>, controller0: __il::Gc<crate::GlobalNamespace::VRController>, controller1: __il::Gc<crate::GlobalNamespace::VRController>, trackedPoseDriver: __il::Gc<crate::UnityEngine::SpatialTracking::TrackedPoseDriver>, overrideDisableMovement: bool, pausedController: __il::Gc<crate::GlobalNamespace::PauseController>);
            ctor fn New();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
