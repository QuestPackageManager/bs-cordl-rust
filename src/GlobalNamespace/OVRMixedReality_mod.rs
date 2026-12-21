use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRMixedReality")]
cordl_type! {
    #[il2cpp("", "OVRMixedReality", feature = "OVRMixedReality")]
    class OVRMixedReality: __il::Il2CppObject {
        methods {
            static fn Cleanup();
            static fn RecenterPose();
            static fn Update(parentObject: __il::Gc<crate::UnityEngine::GameObject>, mainCamera: __il::Gc<crate::UnityEngine::Camera>, configuration: __il::Gc<crate::GlobalNamespace::OVRMixedRealityCaptureConfiguration>, trackingOrigin: crate::GlobalNamespace::OVRManager_TrackingOrigin);
        }
    }
}
