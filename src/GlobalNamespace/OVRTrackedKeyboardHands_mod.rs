use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRTrackedKeyboardHands")]
cordl_type! {
    #[il2cpp("", "OVRTrackedKeyboardHands", feature = "OVRTrackedKeyboardHands")]
    class OVRTrackedKeyboardHands: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub LeftHandPresence: __il::Gc<crate::UnityEngine::GameObject>,
            pub RightHandPresence: __il::Gc<crate::UnityEngine::GameObject>,
            pub handPresenceInitialized_: bool,
            pub leftHandRoot_: __il::Gc<crate::UnityEngine::Transform>,
            pub rightHandRoot_: __il::Gc<crate::UnityEngine::Transform>,
            pub KeyboardTracker: __il::Gc<crate::GlobalNamespace::OVRTrackedKeyboard>,
            pub cameraRig_: __il::Gc<crate::GlobalNamespace::OVRCameraRig>,
            pub leftHand_: __il::Gc<crate::GlobalNamespace::OVRHand>,
            pub leftHandSkeleton_: __il::Gc<crate::GlobalNamespace::OVRSkeleton>,
            pub leftHandSkeletonRenderer_: __il::Gc<crate::GlobalNamespace::OVRSkeletonRenderer>,
            pub leftHandSkeletonRendererGO_: __il::Gc<crate::UnityEngine::GameObject>,
            pub leftHandSkinnedMeshRenderer_: __il::Gc<crate::UnityEngine::SkinnedMeshRenderer>,
            pub leftHandMeshRenderer_: __il::Gc<crate::GlobalNamespace::OVRMeshRenderer>,
            pub rightHand_: __il::Gc<crate::GlobalNamespace::OVRHand>,
            pub rightHandSkeleton_: __il::Gc<crate::GlobalNamespace::OVRSkeleton>,
            pub rightHandSkeletonRenderer_: __il::Gc<crate::GlobalNamespace::OVRSkeletonRenderer>,
            pub rightHandSkeletonRendererGO_: __il::Gc<crate::UnityEngine::GameObject>,
            pub rightHandMeshRenderer_: __il::Gc<crate::GlobalNamespace::OVRMeshRenderer>,
            pub rightHandSkinnedMeshRenderer_: __il::Gc<crate::UnityEngine::SkinnedMeshRenderer>,
            pub _RightHandOverKeyboard_k__BackingField: bool,
            pub _LeftHandOverKeyboard_k__BackingField: bool,
            pub lastVisibilityEvent_: crate::System::Nullable_1<crate::GlobalNamespace::OVRTrackedKeyboardHands_TrackedKeyboardHandsVisibilityChangedEvent>,
            pub boneMappings_: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::OVRTrackedKeyboardHands_HandBoneMapping>>,
            pub HandsMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub keyboardPositionID_: i32,
            pub keyboardRotationID_: i32,
            pub keyboardScaleID_: i32,
        }
        consts {
            FORWARD_OFFSET: f32 = -0.02f32;
            XSCALE: f32 = 0.73f32;
            YSCALE: f32 = 0.8f32;
        }
        types {
            #[cfg(feature = "OVRTrackedKeyboardHands+HandBoneMapping")]
            pub HandBoneMapping = crate::GlobalNamespace::OVRTrackedKeyboardHands_HandBoneMapping;
            #[cfg(feature = "OVRTrackedKeyboardHands+TrackedKeyboardHandsVisibilityChangedEvent")]
            pub TrackedKeyboardHandsVisibilityChangedEvent = crate::GlobalNamespace::OVRTrackedKeyboardHands_TrackedKeyboardHandsVisibilityChangedEvent;
        }
        methods {
            inst fn Awake();
            inst fn ComputeOpacity(distance: f32, innerThreshold: f32, outerThreshold: f32) -> f32;
            inst fn DisableHandObjects();
            inst fn GetHandDistanceToKeyboard(handSkeleton: __il::Gc<crate::GlobalNamespace::OVRSkeleton>) -> f32;
            inst fn LateUpdate();
            ctor fn New();
            inst fn RetargetHandTrackingToHandPresence();
            inst fn SetHandModelsEnabled(enableLeftModel: bool, enableRightModel: bool);
            inst fn ShouldEnableModel(distance: f32) -> bool;
            inst fn ShouldEnablePassthrough(distance: f32) -> bool;
            inst fn Start();
            inst fn StopHandPresence();
            inst fn TrackedKeyboardActiveUpdated(e: crate::GlobalNamespace::OVRTrackedKeyboard_TrackedKeyboardSetActiveEvent);
            inst fn TrackedKeyboardVisibilityChanged(e: crate::GlobalNamespace::OVRTrackedKeyboard_TrackedKeyboardVisibilityChangedEvent);
            inst fn _ctor() = ".ctor";
            inst fn get_AreControllersActive() -> bool;
            inst fn get_LeftHandOverKeyboard() -> bool;
            inst fn get_RightHandOverKeyboard() -> bool;
            inst fn set_LeftHandOverKeyboard(value: bool);
            inst fn set_RightHandOverKeyboard(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_OVRTrackedKeyboardHands+HandBoneMapping")]
cordl_type! {
    #[il2cpp("", "OVRTrackedKeyboardHands/HandBoneMapping", feature = "OVRTrackedKeyboardHands+HandBoneMapping")]
    struct OVRTrackedKeyboardHands_HandBoneMapping {
        fields {
            pub LeftHandTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub LeftPresenceTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub RightHandTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub RightPresenceTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub BoneName: crate::GlobalNamespace::OVRSkeleton_BoneId,
            pub HandPresenceLeftBoneName: __il::Gc<__il::Il2CppString>,
            pub HandPresenceRightBoneName: __il::Gc<__il::Il2CppString>,
        }
    }
}
#[cfg(feature = "cordl_class_OVRTrackedKeyboardHands+TrackedKeyboardHandsVisibilityChangedEvent")]
cordl_type! {
    #[il2cpp("", "OVRTrackedKeyboardHands/TrackedKeyboardHandsVisibilityChangedEvent", feature = "OVRTrackedKeyboardHands+TrackedKeyboardHandsVisibilityChangedEvent")]
    struct OVRTrackedKeyboardHands_TrackedKeyboardHandsVisibilityChangedEvent {
        fields {
            pub leftVisible: bool,
            pub rightVisible: bool,
        }
    }
}
