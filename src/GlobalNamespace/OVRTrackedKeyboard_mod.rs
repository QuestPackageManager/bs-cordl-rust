use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRTrackedKeyboard")]
cordl_type! {
    #[il2cpp("", "OVRTrackedKeyboard", feature = "OVRTrackedKeyboard")]
    class OVRTrackedKeyboard: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _CurrentKeyboardAngleFromUp_k__BackingField: f32,
            pub _TrackingState_k__BackingField: crate::GlobalNamespace::OVRTrackedKeyboard_TrackedKeyboardState,
            pub _ActiveKeyboardInfo_k__BackingField: crate::GlobalNamespace::OVRKeyboard_TrackedKeyboardInfo,
            pub _SystemKeyboardInfo_k__BackingField: crate::GlobalNamespace::OVRKeyboard_TrackedKeyboardInfo,
            pub trackingEnabled: bool,
            pub connectionRequired: bool,
            pub showUntracked: bool,
            pub keyboardQueryFlags: crate::GlobalNamespace::OVRPlugin_TrackedKeyboardQueryFlags,
            pub presentation: crate::GlobalNamespace::OVRTrackedKeyboard_KeyboardPresentation,
            pub textureFiltering: crate::GlobalNamespace::OVRTextureQualityFiltering,
            pub mipmapBias: f32,
            pub PassthroughBorderMultiplier: f32,
            pub keyboardModelShader: __il::Gc<crate::UnityEngine::Shader>,
            pub keyboardModelAlphaBlendShader: __il::Gc<crate::UnityEngine::Shader>,
            pub currentKeyboardPresentationStyles: crate::GlobalNamespace::OVRPlugin_TrackedKeyboardPresentationStyles,
            pub projectedPassthroughOpaque_: __il::Gc<crate::GlobalNamespace::OVROverlay>,
            pub activeKeyboardRenderers_: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::MeshRenderer>>>,
            pub activeKeyboardMesh_: __il::Gc<crate::UnityEngine::GameObject>,
            pub activeKeyboardMeshRenderer_: __il::Gc<crate::UnityEngine::MeshRenderer>,
            pub passthroughQuad_: __il::Gc<crate::UnityEngine::GameObject>,
            pub dynamicQualityTexture_: __il::Gc<crate::UnityEngine::Texture2D>,
            pub untrackedPosition_: crate::UnityEngine::Vector3,
            pub PassthroughShader: __il::Gc<crate::UnityEngine::Shader>,
            pub projectedPassthroughRoot: __il::Gc<crate::UnityEngine::Transform>,
            pub projectedPassthroughMesh: __il::Gc<crate::UnityEngine::MeshFilter>,
            pub ProjectedPassthroughMR: __il::Gc<crate::GlobalNamespace::OVRPassthroughLayer>,
            pub TrackedKeyboardActiveChanged: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::OVRTrackedKeyboard_TrackedKeyboardSetActiveEvent>>,
            pub TrackedKeyboardVisibilityChanged: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::OVRTrackedKeyboard_TrackedKeyboardVisibilityChangedEvent>>,
            pub ActiveKeyboardTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub HandsOverKeyboard: bool,
            pub cameraRig_: __il::Gc<crate::GlobalNamespace::OVRCameraRig>,
            pub updateKeyboardRoutine_: __il::Gc<crate::UnityEngine::Coroutine>,
            pub keyboardBoundingBox_: __il::Gc<crate::UnityEngine::BoxCollider>,
            pub staleTimeoutCounter_: f32,
            pub reacquisitionTimer_: f32,
            pub sendFilteredPoseEventTimer_: f32,
            pub skippedPoseCount_: i32,
            pub EWAPosition: crate::System::Nullable_1<crate::UnityEngine::Vector3>,
            pub EWARotation: crate::System::Nullable_1<crate::UnityEngine::Quaternion>,
            pub HAND_HEIGHT_TUNING: f32,
            pub UseHeuristicRollback: bool,
        }
        consts {
            FILTERED_POSE_TIMEOUT: f32 = 15f32;
            STALE_TIMEOUT: f32 = 10f32;
        }
        types {
            #[cfg(feature = "OVRTrackedKeyboard+KeyboardPresentation")]
            pub KeyboardPresentation = crate::GlobalNamespace::OVRTrackedKeyboard_KeyboardPresentation;
            #[cfg(feature = "OVRTrackedKeyboard+TrackedKeyboardSetActiveEvent")]
            pub TrackedKeyboardSetActiveEvent = crate::GlobalNamespace::OVRTrackedKeyboard_TrackedKeyboardSetActiveEvent;
            #[cfg(feature = "OVRTrackedKeyboard+TrackedKeyboardState")]
            pub TrackedKeyboardState = crate::GlobalNamespace::OVRTrackedKeyboard_TrackedKeyboardState;
            #[cfg(feature = "OVRTrackedKeyboard+TrackedKeyboardVisibilityChangedEvent")]
            pub TrackedKeyboardVisibilityChangedEvent = crate::GlobalNamespace::OVRTrackedKeyboard_TrackedKeyboardVisibilityChangedEvent;
        }
        methods {
            inst fn DispatchVisibilityEvent(timeOut: bool);
            inst fn Dispose();
            inst fn GetDistanceToKeyboard(point: crate::UnityEngine::Vector3) -> f32;
            inst fn GetKeyboardVisibility() -> bool;
            inst fn InitializeHandPresenceData() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn InitializeKeyboardInfo();
            inst fn KeyboardTrackerIsRunning() -> bool;
            inst fn LaunchLocalKeyboardSelectionDialog();
            inst fn LaunchOverlayIntent(dataUri: __il::Gc<__il::Il2CppString>);
            inst fn LaunchRemoteKeyboardSelectionDialog();
            inst fn LoadKeyboardMesh();
            inst fn LoadRuntimeKeyboardMesh() -> __il::Gc<crate::UnityEngine::GameObject>;
            ctor fn New();
            inst fn RegisterPassthroughMeshToSDK();
            inst fn SetKeyboardState(state: crate::GlobalNamespace::OVRTrackedKeyboard_TrackedKeyboardState);
            inst fn Start() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn StartKeyboardTrackingCoroutine() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn StopKeyboardTrackingInternal();
            inst fn UpdateKeyboardPose() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn UpdateKeyboardVisibility();
            inst fn UpdatePresentation(isVisible: bool);
            inst fn UpdateSkippedPoseTimer();
            inst fn UpdateTextureQuality();
            inst fn UpdateTrackingStateCoroutine() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn _ctor() = ".ctor";
            inst fn get_ActiveKeyboardInfo() -> crate::GlobalNamespace::OVRKeyboard_TrackedKeyboardInfo;
            inst fn get_ConnectionRequired() -> bool;
            inst fn get_CurrentKeyboardAngleFromUp() -> f32;
            inst fn get_KeyboardQueryFlags() -> crate::GlobalNamespace::OVRPlugin_TrackedKeyboardQueryFlags;
            inst fn get_PassthroughOverlay() -> __il::Gc<crate::GlobalNamespace::OVROverlay>;
            inst fn get_Presentation() -> crate::GlobalNamespace::OVRTrackedKeyboard_KeyboardPresentation;
            inst fn get_RemoteKeyboard() -> bool;
            inst fn get_ShowUntracked() -> bool;
            inst fn get_SystemKeyboardInfo() -> crate::GlobalNamespace::OVRKeyboard_TrackedKeyboardInfo;
            inst fn get_TrackingEnabled() -> bool;
            inst fn get_TrackingState() -> crate::GlobalNamespace::OVRTrackedKeyboard_TrackedKeyboardState;
            inst fn set_ActiveKeyboardInfo(value: crate::GlobalNamespace::OVRKeyboard_TrackedKeyboardInfo);
            inst fn set_ConnectionRequired(value: bool);
            inst fn set_CurrentKeyboardAngleFromUp(value: f32);
            inst fn set_KeyboardQueryFlags(value: crate::GlobalNamespace::OVRPlugin_TrackedKeyboardQueryFlags);
            inst fn set_PassthroughOverlay(value: __il::Gc<crate::GlobalNamespace::OVROverlay>);
            inst fn set_Presentation(value: crate::GlobalNamespace::OVRTrackedKeyboard_KeyboardPresentation);
            inst fn set_RemoteKeyboard(value: bool);
            inst fn set_ShowUntracked(value: bool);
            inst fn set_SystemKeyboardInfo(value: crate::GlobalNamespace::OVRKeyboard_TrackedKeyboardInfo);
            inst fn set_TrackingEnabled(value: bool);
            inst fn set_TrackingState(value: crate::GlobalNamespace::OVRTrackedKeyboard_TrackedKeyboardState);
        }
    }
}
#[cfg(feature = "cordl_class_OVRTrackedKeyboard+KeyboardPresentation")]
cordl_type! {
    #[il2cpp("", "OVRTrackedKeyboard/KeyboardPresentation")]
    enum OVRTrackedKeyboard_KeyboardPresentation: i32 {
        PreferMR = 1i32,
        PreferOpaque = 0i32,
    }
}
#[cfg(feature = "cordl_class_OVRTrackedKeyboard+TrackedKeyboardSetActiveEvent")]
cordl_type! {
    #[il2cpp("", "OVRTrackedKeyboard/TrackedKeyboardSetActiveEvent", feature = "OVRTrackedKeyboard+TrackedKeyboardSetActiveEvent")]
    struct OVRTrackedKeyboard_TrackedKeyboardSetActiveEvent {
        fields {
            pub IsEnabled: bool,
        }
        methods {
            inst fn _ctor(isEnabled: bool) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRTrackedKeyboard+TrackedKeyboardState")]
cordl_type! {
    #[il2cpp("", "OVRTrackedKeyboard/TrackedKeyboardState")]
    enum OVRTrackedKeyboard_TrackedKeyboardState: i32 {
        Error = 6i32,
        ErrorExtensionFailed = 7i32,
        NoTrackableKeyboard = 1i32,
        Offline = 2i32,
        Stale = 4i32,
        StartedNotTracked = 3i32,
        Uninitialized = 0i32,
        Valid = 5i32,
    }
}
#[cfg(feature = "cordl_class_OVRTrackedKeyboard+TrackedKeyboardVisibilityChangedEvent")]
cordl_type! {
    #[il2cpp("", "OVRTrackedKeyboard/TrackedKeyboardVisibilityChangedEvent", feature = "OVRTrackedKeyboard+TrackedKeyboardVisibilityChangedEvent")]
    struct OVRTrackedKeyboard_TrackedKeyboardVisibilityChangedEvent {
        fields {
            pub ActiveKeyboardName: __il::Gc<__il::Il2CppString>,
            pub State: crate::GlobalNamespace::OVRTrackedKeyboard_TrackedKeyboardState,
            pub TrackingTimeout: bool,
        }
        methods {
            inst fn _ctor(keyboardModel: __il::Gc<__il::Il2CppString>, state: crate::GlobalNamespace::OVRTrackedKeyboard_TrackedKeyboardState, timeout: bool) = ".ctor";
        }
    }
}
