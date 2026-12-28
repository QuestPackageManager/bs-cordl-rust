use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRBody")]
cordl_type! {
    #[il2cpp("", "OVRBody", feature = "OVRBody")]
    class OVRBody: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::GlobalNamespace::OVRSkeletonRenderer_IOVRSkeletonRendererDataProvider,
            crate::GlobalNamespace::OVRSkeleton_IOVRSkeletonDataProvider,
        }
        fields {
            pub _bodyState: crate::GlobalNamespace::OVRPlugin_BodyState,
            pub _boneRotations: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::OVRPlugin_Quatf>>,
            pub _boneTranslations: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::OVRPlugin_Vector3f>>,
            pub _dataChangedSinceLastQuery: bool,
            pub _hasData: bool,
            pub _onPermissionGranted: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>,
            pub _providedSkeletonType: crate::GlobalNamespace::OVRPlugin_BodyJointSet,
        }
        consts {
            BodyTrackingPermission: crate::GlobalNamespace::OVRPermissionsRequester_Permission = <crate::GlobalNamespace::OVRPermissionsRequester_Permission>::BodyTracking;
        }
        methods {
            inst fn Awake();
            inst fn GetBodyState(step: crate::GlobalNamespace::OVRPlugin_Step);
            inst fn GetBodyTrackingCalibrationStatus() -> crate::GlobalNamespace::OVRPlugin_BodyTrackingCalibrationState;
            inst fn GetBodyTrackingFidelityStatus() -> crate::GlobalNamespace::OVRPlugin_BodyTrackingFidelity2;
            ctor fn New();
            inst fn OVRSkeletonRenderer_IOVRSkeletonRendererDataProvider_GetSkeletonRendererData() -> crate::GlobalNamespace::OVRSkeletonRenderer_SkeletonRendererData = "OVRSkeletonRenderer.IOVRSkeletonRendererDataProvider.GetSkeletonRendererData";
            inst fn OVRSkeleton_IOVRSkeletonDataProvider_GetSkeletonPoseData() -> crate::GlobalNamespace::OVRSkeleton_SkeletonPoseData = "OVRSkeleton.IOVRSkeletonDataProvider.GetSkeletonPoseData";
            inst fn OVRSkeleton_IOVRSkeletonDataProvider_GetSkeletonType() -> crate::GlobalNamespace::OVRSkeleton_SkeletonType = "OVRSkeleton.IOVRSkeletonDataProvider.GetSkeletonType";
            inst fn OVRSkeleton_IOVRSkeletonDataProvider_get_enabled() -> bool = "OVRSkeleton.IOVRSkeletonDataProvider.get_enabled";
            inst fn OnDestroy();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn OnPermissionGranted(permissionId: __il::Gc<__il::Il2CppString>);
            static fn ResetBodyTrackingCalibration() -> bool;
            static fn SetRequestedJointSet(jointSet: crate::GlobalNamespace::OVRPlugin_BodyJointSet) -> bool;
            static fn StartBodyTracking() -> bool;
            static fn SuggestBodyTrackingCalibrationOverride(height: f32) -> bool;
            inst fn Update();
            inst fn _ctor() = ".ctor";
            inst fn get_BodyState() -> crate::System::Nullable_1<crate::GlobalNamespace::OVRPlugin_BodyState>;
            static fn get_Fidelity() -> crate::GlobalNamespace::OVRPlugin_BodyTrackingFidelity2;
            inst fn get_ProvidedSkeletonType() -> crate::GlobalNamespace::OVRPlugin_BodyJointSet;
            static fn set_Fidelity(value: crate::GlobalNamespace::OVRPlugin_BodyTrackingFidelity2);
            inst fn set_ProvidedSkeletonType(value: crate::GlobalNamespace::OVRPlugin_BodyJointSet);
        }
    }
}
