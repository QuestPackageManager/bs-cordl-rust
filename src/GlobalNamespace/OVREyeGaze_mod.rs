use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVREyeGaze")]
cordl_type! {
    #[il2cpp("", "OVREyeGaze", feature = "OVREyeGaze")]
    class OVREyeGaze: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub Eye: crate::GlobalNamespace::OVREyeGaze_EyeId,
            pub _Confidence_k__BackingField: f32,
            pub ConfidenceThreshold: f32,
            pub ApplyPosition: bool,
            pub ApplyRotation: bool,
            pub _currentEyeGazesState: crate::GlobalNamespace::OVRPlugin_EyeGazesState,
            pub ReferenceFrame: __il::Gc<crate::UnityEngine::Transform>,
            pub TrackingMode: crate::GlobalNamespace::OVREyeGaze_EyeTrackingMode,
            pub _initialRotationOffset: crate::UnityEngine::Quaternion,
            pub _viewTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _onPermissionGranted: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>,
        }
        consts {
            EyeTrackingPermission: crate::GlobalNamespace::OVRPermissionsRequester_Permission = <crate::GlobalNamespace::OVRPermissionsRequester_Permission>::EyeTracking;
        }
        types {
            #[cfg(feature = "OVREyeGaze+EyeId")]
            pub EyeId = crate::GlobalNamespace::OVREyeGaze_EyeId;
            #[cfg(feature = "OVREyeGaze+EyeTrackingMode")]
            pub EyeTrackingMode = crate::GlobalNamespace::OVREyeGaze_EyeTrackingMode;
        }
        methods {
            inst fn Awake();
            inst fn CalculateEyeRotation(eyeRotation: crate::UnityEngine::Quaternion) -> crate::UnityEngine::Quaternion;
            ctor fn New();
            inst fn OnDestroy();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn OnPermissionGranted(permissionId: __il::Gc<__il::Il2CppString>);
            inst fn PrepareHeadDirection();
            inst fn Start();
            inst fn StartEyeTracking() -> bool;
            inst fn Update();
            inst fn _ctor() = ".ctor";
            inst fn get_Confidence() -> f32;
            inst fn get_EyeTrackingEnabled() -> bool;
            inst fn set_Confidence(value: f32);
        }
    }
}
#[cfg(feature = "cordl_class_OVREyeGaze+EyeId")]
cordl_type! {
    #[il2cpp("", "OVREyeGaze/EyeId")]
    enum OVREyeGaze_EyeId: i32 {
        Left = 0i32,
        Right = 1i32,
    }
}
#[cfg(feature = "cordl_class_OVREyeGaze+EyeTrackingMode")]
cordl_type! {
    #[il2cpp("", "OVREyeGaze/EyeTrackingMode")]
    enum OVREyeGaze_EyeTrackingMode: i32 {
        HeadSpace = 0i32,
        WorldSpace = 1i32,
        TrackingSpace = 2i32,
    }
}
