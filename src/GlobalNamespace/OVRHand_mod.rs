use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRHand")]
cordl_type! {
    #[il2cpp("", "OVRHand", feature = "OVRHand")]
    class OVRHand: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::GlobalNamespace::OVRMeshRenderer_IOVRMeshRendererDataProvider,
            crate::GlobalNamespace::OVRMesh_IOVRMeshDataProvider,
            crate::GlobalNamespace::OVRSkeletonRenderer_IOVRSkeletonRendererDataProvider,
            crate::GlobalNamespace::OVRSkeleton_IOVRSkeletonDataProvider,
            crate::UnityEngine::EventSystems::OVRInputModule_InputSource,
        }
        fields {
            pub HandType: crate::GlobalNamespace::OVRHand_Hand,
            pub _pointerPoseRoot: __il::Gc<crate::UnityEngine::Transform>,
            pub m_showState: crate::GlobalNamespace::OVRInput_InputDeviceShowState,
            pub RayHelper: __il::Gc<crate::GlobalNamespace::OVRRayHelper>,
            pub _pointerPoseGO: __il::Gc<crate::UnityEngine::GameObject>,
            pub _handState: crate::GlobalNamespace::OVRPlugin_HandState,
            pub _wasIndexPinching: bool,
            pub _wasReleased: bool,
            pub _handTrackingState: crate::GlobalNamespace::OVRPlugin_HandTrackingState,
            pub _handTrackingStateValid: bool,
            pub _IsDataValid_k__BackingField: bool,
            pub _IsDataHighConfidence_k__BackingField: bool,
            pub _IsTracked_k__BackingField: bool,
            pub _IsSystemGestureInProgress_k__BackingField: bool,
            pub _IsPointerPoseValid_k__BackingField: bool,
            pub _HandScale_k__BackingField: f32,
            pub _HandConfidence_k__BackingField: crate::GlobalNamespace::OVRHand_TrackingConfidence,
            pub _IsDominantHand_k__BackingField: bool,
        }
        types {
            #[cfg(feature = "OVRHand+Hand")]
            pub Hand = crate::GlobalNamespace::OVRHand_Hand;
            #[cfg(feature = "OVRHand+HandFinger")]
            pub HandFinger = crate::GlobalNamespace::OVRHand_HandFinger;
            #[cfg(feature = "OVRHand+MicrogestureType")]
            pub MicrogestureType = crate::GlobalNamespace::OVRHand_MicrogestureType;
            #[cfg(feature = "OVRHand+TrackingConfidence")]
            pub TrackingConfidence = crate::GlobalNamespace::OVRHand_TrackingConfidence;
        }
        methods {
            inst fn Awake();
            inst fn FixedUpdate();
            inst fn GetFingerConfidence(finger: crate::GlobalNamespace::OVRHand_HandFinger) -> crate::GlobalNamespace::OVRHand_TrackingConfidence;
            inst fn GetFingerIsPinching(finger: crate::GlobalNamespace::OVRHand_HandFinger) -> bool;
            inst fn GetFingerPinchStrength(finger: crate::GlobalNamespace::OVRHand_HandFinger) -> f32;
            inst fn GetHand() -> crate::GlobalNamespace::OVRPlugin_Hand;
            inst fn GetHandState(step: crate::GlobalNamespace::OVRPlugin_Step);
            inst fn GetMicrogestureType() -> crate::GlobalNamespace::OVRHand_MicrogestureType;
            inst fn GetPointerRayTransform() -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn InitializePointerPose();
            inst fn IsActive() -> bool;
            inst fn IsPressed() -> bool;
            inst fn IsReleased() -> bool;
            inst fn IsValid() -> bool;
            ctor fn New();
            inst fn OVRMeshRenderer_IOVRMeshRendererDataProvider_GetMeshRendererData() -> crate::GlobalNamespace::OVRMeshRenderer_MeshRendererData = "OVRMeshRenderer.IOVRMeshRendererDataProvider.GetMeshRendererData";
            inst fn OVRMesh_IOVRMeshDataProvider_GetMeshType() -> crate::GlobalNamespace::OVRMesh_MeshType = "OVRMesh.IOVRMeshDataProvider.GetMeshType";
            inst fn OVRSkeletonRenderer_IOVRSkeletonRendererDataProvider_GetSkeletonRendererData() -> crate::GlobalNamespace::OVRSkeletonRenderer_SkeletonRendererData = "OVRSkeletonRenderer.IOVRSkeletonRendererDataProvider.GetSkeletonRendererData";
            inst fn OVRSkeleton_IOVRSkeletonDataProvider_GetSkeletonPoseData() -> crate::GlobalNamespace::OVRSkeleton_SkeletonPoseData = "OVRSkeleton.IOVRSkeletonDataProvider.GetSkeletonPoseData";
            inst fn OVRSkeleton_IOVRSkeletonDataProvider_GetSkeletonType() -> crate::GlobalNamespace::OVRSkeleton_SkeletonType = "OVRSkeleton.IOVRSkeletonDataProvider.GetSkeletonType";
            inst fn OVRSkeleton_IOVRSkeletonDataProvider_get_enabled() -> bool = "OVRSkeleton.IOVRSkeletonDataProvider.get_enabled";
            inst fn OnDestroy();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn OnSceneChanged(unloading: crate::UnityEngine::SceneManagement::Scene, loading: crate::UnityEngine::SceneManagement::Scene);
            inst fn OnValidate();
            inst fn ShouldShowHandUIRay() -> bool;
            inst fn Update();
            inst fn UpdatePointerRay(rayData: crate::GlobalNamespace::OVRInputRayData);
            inst fn _ctor() = ".ctor";
            static fn get_GlobalHandSkeletonVersion() -> crate::GlobalNamespace::OVRHandSkeletonVersion;
            inst fn get_HandConfidence() -> crate::GlobalNamespace::OVRHand_TrackingConfidence;
            inst fn get_HandScale() -> f32;
            inst fn get_IsDataHighConfidence() -> bool;
            inst fn get_IsDataValid() -> bool;
            inst fn get_IsDominantHand() -> bool;
            inst fn get_IsPointerPoseValid() -> bool;
            inst fn get_IsSystemGestureInProgress() -> bool;
            inst fn get_IsTracked() -> bool;
            inst fn get_PointerPose() -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn set_HandConfidence(value: crate::GlobalNamespace::OVRHand_TrackingConfidence);
            inst fn set_HandScale(value: f32);
            inst fn set_IsDataHighConfidence(value: bool);
            inst fn set_IsDataValid(value: bool);
            inst fn set_IsDominantHand(value: bool);
            inst fn set_IsPointerPoseValid(value: bool);
            inst fn set_IsSystemGestureInProgress(value: bool);
            inst fn set_IsTracked(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_OVRHand+Hand")]
cordl_type! {
    #[il2cpp("", "OVRHand/Hand")]
    enum OVRHand_Hand: i32 {
        HandLeft = 0i32,
        HandRight = 1i32,
        None = -1i32,
    }
}
#[cfg(feature = "cordl_class_OVRHand+HandFinger")]
cordl_type! {
    #[il2cpp("", "OVRHand/HandFinger")]
    enum OVRHand_HandFinger: i32 {
        Index = 1i32,
        Max = 5i32,
        Middle = 2i32,
        Pinky = 4i32,
        Ring = 3i32,
        Thumb = 0i32,
    }
}
#[cfg(feature = "cordl_class_OVRHand+MicrogestureType")]
cordl_type! {
    #[il2cpp("", "OVRHand/MicrogestureType")]
    enum OVRHand_MicrogestureType: i32 {
        Invalid = -1i32,
        NoGesture = 0i32,
        SwipeBackward = 4i32,
        SwipeForward = 3i32,
        SwipeLeft = 1i32,
        SwipeRight = 2i32,
        ThumbTap = 5i32,
    }
}
#[cfg(feature = "cordl_class_OVRHand+TrackingConfidence")]
cordl_type! {
    #[il2cpp("", "OVRHand/TrackingConfidence")]
    enum OVRHand_TrackingConfidence: i32 {
        High = 1065353216i32,
        Low = 0i32,
    }
}
