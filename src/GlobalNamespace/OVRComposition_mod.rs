use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRComposition")]
cordl_type! {
    #[il2cpp("", "OVRComposition", feature = "OVRComposition")]
    class OVRComposition: __il::Il2CppObject, contract = OVRComposition_Methods {
        fields {
            pub cameraInTrackingSpace: bool,
            pub cameraRig: __il::Gc<crate::GlobalNamespace::OVRCameraRig>,
            pub usingLastAttachedNodePose: bool,
            pub lastAttachedNodePose: crate::GlobalNamespace::OVRPose,
        }
        methods {
            abstract(6) fn Cleanup();
            abstract(4) fn CompositionMethod() -> crate::GlobalNamespace::OVRManager_CompositionMethod;
            inst fn ComputeCameraTrackingSpacePose(extrinsics: crate::GlobalNamespace::OVRPlugin_CameraExtrinsics) -> crate::GlobalNamespace::OVRPose;
            inst fn ComputeCameraWorldSpacePose(extrinsics: crate::GlobalNamespace::OVRPlugin_CameraExtrinsics, mainCamera: __il::Gc<crate::UnityEngine::Camera>) -> crate::GlobalNamespace::OVRPose;
            ctor fn New(parentObject: __il::Gc<crate::UnityEngine::GameObject>, mainCamera: __il::Gc<crate::UnityEngine::Camera>, configuration: __il::Gc<crate::GlobalNamespace::OVRMixedRealityCaptureConfiguration>);
            virtual(7) fn RecenterPose();
            inst fn RefreshCameraRig(parentObject: __il::Gc<crate::UnityEngine::GameObject>, mainCamera: __il::Gc<crate::UnityEngine::Camera>);
            abstract(5) fn Update(gameObject: __il::Gc<crate::UnityEngine::GameObject>, mainCamera: __il::Gc<crate::UnityEngine::Camera>, configuration: __il::Gc<crate::GlobalNamespace::OVRMixedRealityCaptureConfiguration>, trackingOrigin: crate::GlobalNamespace::OVRManager_TrackingOrigin);
            inst fn _ctor(parentObject: __il::Gc<crate::UnityEngine::GameObject>, mainCamera: __il::Gc<crate::UnityEngine::Camera>, configuration: __il::Gc<crate::GlobalNamespace::OVRMixedRealityCaptureConfiguration>) = ".ctor";
        }
    }
}
