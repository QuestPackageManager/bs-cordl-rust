use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRPermissionsRequester")]
cordl_type! {
    #[il2cpp("", "OVRPermissionsRequester", feature = "OVRPermissionsRequester")]
    class OVRPermissionsRequester: __il::Il2CppObject {
        consts {
            BodyTrackingPermission: &'static str = "com.oculus.permission.BODY_TRACKING";
            EyeTrackingPermission: &'static str = "com.oculus.permission.EYE_TRACKING";
            FaceTrackingPermission: &'static str = "com.oculus.permission.FACE_TRACKING";
            RecordAudioPermission: &'static str = "android.permission.RECORD_AUDIO";
            ScenePermission: &'static str = "com.oculus.permission.USE_SCENE";
        }
        types {
            #[cfg(feature = "OVRPermissionsRequester+Permission")]
            pub Permission = crate::GlobalNamespace::OVRPermissionsRequester_Permission;
        }
        methods {
            static fn BuildPermissionCallbacks() -> __il::Gc<crate::UnityEngine::Android::PermissionCallbacks>;
            static fn GetPermissionId(permission: crate::GlobalNamespace::OVRPermissionsRequester_Permission) -> __il::Gc<__il::Il2CppString>;
            static fn IsPermissionGranted(permission: crate::GlobalNamespace::OVRPermissionsRequester_Permission) -> bool;
            static fn IsPermissionSupportedByPlatform(permission: crate::GlobalNamespace::OVRPermissionsRequester_Permission) -> bool;
            static fn Request(permissions: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::GlobalNamespace::OVRPermissionsRequester_Permission>>);
            static fn RequestPermissions(permissions: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::GlobalNamespace::OVRPermissionsRequester_Permission>>);
            static fn ShouldRequestPermission(permission: crate::GlobalNamespace::OVRPermissionsRequester_Permission) -> bool;
            static fn add_PermissionGranted(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            static fn remove_PermissionGranted(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
        }
    }
}
#[cfg(feature = "cordl_class_OVRPermissionsRequester+Permission")]
cordl_type! {
    #[il2cpp("", "OVRPermissionsRequester/Permission")]
    enum OVRPermissionsRequester_Permission: i32 {
        BodyTracking = 1i32,
        EyeTracking = 2i32,
        FaceTracking = 0i32,
        RecordAudio = 4i32,
        Scene = 3i32,
    }
}
