use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+SpatialTracking+TrackedPoseDriver")]
cordl_type! {
    #[il2cpp("UnityEngine.SpatialTracking", "TrackedPoseDriver", feature = "UnityEngine+SpatialTracking+TrackedPoseDriver")]
    class TrackedPoseDriver: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub m_Device: crate::UnityEngine::SpatialTracking::TrackedPoseDriver_DeviceType,
            pub m_PoseSource: crate::UnityEngine::SpatialTracking::TrackedPoseDriver_TrackedPose,
            pub m_PoseProviderComponent: __il::Gc<crate::UnityEngine::Experimental::XR::Interaction::BasePoseProvider>,
            pub m_TrackingType: crate::UnityEngine::SpatialTracking::TrackedPoseDriver_TrackingType,
            pub m_UpdateType: crate::UnityEngine::SpatialTracking::TrackedPoseDriver_UpdateType,
            pub m_UseRelativeTransform: bool,
            pub m_OriginPose: crate::UnityEngine::Pose,
        }
        types {
            #[cfg(feature = "UnityEngine+SpatialTracking+TrackedPoseDriver+DeviceType")]
            pub DeviceType = crate::UnityEngine::SpatialTracking::TrackedPoseDriver_DeviceType;
            #[cfg(feature = "UnityEngine+SpatialTracking+TrackedPoseDriver+TrackedPose")]
            pub TrackedPose = crate::UnityEngine::SpatialTracking::TrackedPoseDriver_TrackedPose;
            #[cfg(feature = "UnityEngine+SpatialTracking+TrackedPoseDriver+TrackingType")]
            pub TrackingType = crate::UnityEngine::SpatialTracking::TrackedPoseDriver_TrackingType;
            #[cfg(feature = "UnityEngine+SpatialTracking+TrackedPoseDriver+UpdateType")]
            pub UpdateType = crate::UnityEngine::SpatialTracking::TrackedPoseDriver_UpdateType;
        }
        methods {
            virtual(4) fn Awake();
            inst fn CacheLocalPosition();
            virtual(8) fn FixedUpdate();
            inst fn GetPoseData(device: crate::UnityEngine::SpatialTracking::TrackedPoseDriver_DeviceType, poseSource: crate::UnityEngine::SpatialTracking::TrackedPoseDriver_TrackedPose, resultPose: __il::ByRefMut<crate::UnityEngine::Pose>) -> crate::UnityEngine::SpatialTracking::PoseDataFlags;
            inst fn HasStereoCamera() -> bool;
            ctor fn New();
            virtual(10) fn OnBeforeRender();
            virtual(5) fn OnDestroy();
            virtual(7) fn OnDisable();
            virtual(6) fn OnEnable();
            virtual(12) fn PerformUpdate();
            inst fn ResetToCachedLocalPosition();
            virtual(11) fn SetLocalTransform(newPosition: crate::UnityEngine::Vector3, newRotation: crate::UnityEngine::Quaternion, poseFlags: crate::UnityEngine::SpatialTracking::PoseDataFlags);
            inst fn SetPoseSource(deviceType: crate::UnityEngine::SpatialTracking::TrackedPoseDriver_DeviceType, pose: crate::UnityEngine::SpatialTracking::TrackedPoseDriver_TrackedPose) -> bool;
            inst fn TransformPoseByOriginIfNeeded(pose: crate::UnityEngine::Pose) -> crate::UnityEngine::Pose;
            virtual(9) fn Update();
            inst fn _ctor() = ".ctor";
            inst fn get_UseRelativeTransform() -> bool;
            inst fn get_deviceType() -> crate::UnityEngine::SpatialTracking::TrackedPoseDriver_DeviceType;
            inst fn get_originPose() -> crate::UnityEngine::Pose;
            inst fn get_poseProviderComponent() -> __il::Gc<crate::UnityEngine::Experimental::XR::Interaction::BasePoseProvider>;
            inst fn get_poseSource() -> crate::UnityEngine::SpatialTracking::TrackedPoseDriver_TrackedPose;
            inst fn get_trackingType() -> crate::UnityEngine::SpatialTracking::TrackedPoseDriver_TrackingType;
            inst fn get_updateType() -> crate::UnityEngine::SpatialTracking::TrackedPoseDriver_UpdateType;
            inst fn set_UseRelativeTransform(value: bool);
            inst fn set_deviceType(value: crate::UnityEngine::SpatialTracking::TrackedPoseDriver_DeviceType);
            inst fn set_originPose(value: crate::UnityEngine::Pose);
            inst fn set_poseProviderComponent(value: __il::Gc<crate::UnityEngine::Experimental::XR::Interaction::BasePoseProvider>);
            inst fn set_poseSource(value: crate::UnityEngine::SpatialTracking::TrackedPoseDriver_TrackedPose);
            inst fn set_trackingType(value: crate::UnityEngine::SpatialTracking::TrackedPoseDriver_TrackingType);
            inst fn set_updateType(value: crate::UnityEngine::SpatialTracking::TrackedPoseDriver_UpdateType);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+SpatialTracking+TrackedPoseDriver+DeviceType")]
cordl_type! {
    #[il2cpp("UnityEngine.SpatialTracking", "TrackedPoseDriver/DeviceType")]
    enum TrackedPoseDriver_DeviceType: i32 {
        GenericXRController = 1i32,
        GenericXRDevice = 0i32,
        GenericXRRemote = 2i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+SpatialTracking+TrackedPoseDriver+TrackedPose")]
cordl_type! {
    #[il2cpp("UnityEngine.SpatialTracking", "TrackedPoseDriver/TrackedPose")]
    enum TrackedPoseDriver_TrackedPose: i32 {
        Center = 2i32,
        ColorCamera = 6i32,
        DepthCameraDeprecated = 7i32,
        DeviceDeprecated = 9i32,
        FisheyeCameraDeprected = 8i32,
        Head = 3i32,
        LeftEye = 0i32,
        LeftPose = 4i32,
        RemotePose = 10i32,
        RightEye = 1i32,
        RightPose = 5i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+SpatialTracking+TrackedPoseDriver+TrackingType")]
cordl_type! {
    #[il2cpp("UnityEngine.SpatialTracking", "TrackedPoseDriver/TrackingType")]
    enum TrackedPoseDriver_TrackingType: i32 {
        PositionOnly = 2i32,
        RotationAndPosition = 0i32,
        RotationOnly = 1i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+SpatialTracking+TrackedPoseDriver+UpdateType")]
cordl_type! {
    #[il2cpp("UnityEngine.SpatialTracking", "TrackedPoseDriver/UpdateType")]
    enum TrackedPoseDriver_UpdateType: i32 {
        BeforeRender = 2i32,
        Update = 1i32,
        UpdateAndBeforeRender = 0i32,
    }
}
