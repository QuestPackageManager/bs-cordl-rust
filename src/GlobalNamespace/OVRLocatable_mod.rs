use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRLocatable")]
cordl_type! {
    #[il2cpp("", "OVRLocatable", feature = "OVRLocatable")]
    struct OVRLocatable {
        implements {
            crate::GlobalNamespace::IOVRAnchorComponent_1<crate::GlobalNamespace::OVRLocatable>,
            crate::System::IEquatable_1<crate::GlobalNamespace::OVRLocatable>,
        }
        fields {
            pub _Handle_k__BackingField: u64,
        }
        types {
            #[cfg(feature = "OVRLocatable+CopyPosesJob")]
            pub CopyPosesJob = crate::GlobalNamespace::OVRLocatable_CopyPosesJob;
            #[cfg(feature = "OVRLocatable+GetSceneAnchorPosesJob")]
            pub GetSceneAnchorPosesJob = crate::GlobalNamespace::OVRLocatable_GetSceneAnchorPosesJob;
            #[cfg(feature = "OVRLocatable+GetSpatialAnchorPosesJob")]
            pub GetSpatialAnchorPosesJob = crate::GlobalNamespace::OVRLocatable_GetSpatialAnchorPosesJob;
            #[cfg(feature = "OVRLocatable+SetLocalSpaceTransformsJob")]
            pub SetLocalSpaceTransformsJob = crate::GlobalNamespace::OVRLocatable_SetLocalSpaceTransformsJob;
            #[cfg(feature = "OVRLocatable+SetWorldSpaceTransformsJob")]
            pub SetWorldSpaceTransformsJob = crate::GlobalNamespace::OVRLocatable_SetWorldSpaceTransformsJob;
            #[cfg(feature = "OVRLocatable+TrackingSpacePose")]
            pub TrackingSpacePose = crate::GlobalNamespace::OVRLocatable_TrackingSpacePose;
            #[cfg(feature = "OVRLocatable+TransformPosesJob")]
            pub TransformPosesJob = crate::GlobalNamespace::OVRLocatable_TransformPosesJob;
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_OVRLocatable0(other: crate::GlobalNamespace::OVRLocatable) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn IOVRAnchorComponent_OVRLocatable__FromAnchor(anchor: crate::GlobalNamespace::OVRAnchor) -> crate::GlobalNamespace::OVRLocatable = "IOVRAnchorComponent<OVRLocatable>.FromAnchor";
            inst fn IOVRAnchorComponent_OVRLocatable__get_Handle() -> u64 = "IOVRAnchorComponent<OVRLocatable>.get_Handle";
            inst fn IOVRAnchorComponent_OVRLocatable__get_Type() -> crate::GlobalNamespace::OVRPlugin_SpaceComponentType = "IOVRAnchorComponent<OVRLocatable>.get_Type";
            static fn ScheduleUpdateTransforms(locatables: crate::Unity::Collections::NativeArray_1<crate::GlobalNamespace::OVRLocatable>, transforms: crate::UnityEngine::Jobs::TransformAccessArray, trackingSpaceToWorldSpaceTransform: __il::Gc<crate::UnityEngine::Transform>, posesOut: crate::Unity::Collections::NativeArray_1<crate::GlobalNamespace::OVRLocatable_TrackingSpacePose>, inputDeps: crate::Unity::Jobs::JobHandle) -> crate::Unity::Jobs::JobHandle;
            inst fn SetEnabledAsync(enabled: bool, timeout: f64) -> crate::GlobalNamespace::OVRTask_1<bool>;
            inst fn SetEnabledSafeAsync(enabled: bool, timeout: f64) -> crate::GlobalNamespace::OVRTask_1<bool>;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn TryGetSceneAnchorPose(pose: __il::ByRefMut<crate::GlobalNamespace::OVRLocatable_TrackingSpacePose>) -> bool;
            inst fn TryGetSpatialAnchorPose(pose: __il::ByRefMut<crate::GlobalNamespace::OVRLocatable_TrackingSpacePose>) -> bool;
            static fn UpdateSceneAnchorTransforms(anchors: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::System::Collections::Generic::KeyValuePair_2<crate::GlobalNamespace::OVRAnchor, __il::Gc<crate::UnityEngine::Transform>>>>, trackingSpaceToWorldSpaceTransform: __il::Gc<crate::UnityEngine::Transform>, trackingSpacePoses: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::OVRLocatable_TrackingSpacePose>>);
            static fn _UpdateSceneAnchorTransforms_g__GetLocatableOrDefault_34_0(anchor: crate::GlobalNamespace::OVRAnchor) -> crate::GlobalNamespace::OVRLocatable = "<UpdateSceneAnchorTransforms>g__GetLocatableOrDefault|34_0";
            inst fn _ctor(anchor: crate::GlobalNamespace::OVRAnchor) = ".ctor";
            inst fn get_Handle() -> u64;
            inst fn get_IsEnabled() -> bool;
            inst fn get_IsNull() -> bool;
            inst fn get_Type() -> crate::GlobalNamespace::OVRPlugin_SpaceComponentType;
            static fn op_Equality(lhs: crate::GlobalNamespace::OVRLocatable, rhs: crate::GlobalNamespace::OVRLocatable) -> bool;
            static fn op_Inequality(lhs: crate::GlobalNamespace::OVRLocatable, rhs: crate::GlobalNamespace::OVRLocatable) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_OVRLocatable+CopyPosesJob")]
cordl_type! {
    #[il2cpp("", "OVRLocatable/CopyPosesJob", feature = "OVRLocatable+CopyPosesJob")]
    struct OVRLocatable_CopyPosesJob {
        implements {
            crate::Unity::Jobs::IJobFor,
        }
        fields {
            pub PosesIn: crate::Unity::Collections::NativeArray_1<crate::GlobalNamespace::OVRLocatable_TrackingSpacePose>,
            pub PosesOut: crate::Unity::Collections::NativeArray_1<crate::GlobalNamespace::OVRLocatable_TrackingSpacePose>,
        }
        methods {
            inst fn Execute(index: i32);
        }
    }
}
#[cfg(feature = "cordl_class_OVRLocatable+GetSceneAnchorPosesJob")]
cordl_type! {
    #[il2cpp("", "OVRLocatable/GetSceneAnchorPosesJob", feature = "OVRLocatable+GetSceneAnchorPosesJob")]
    struct OVRLocatable_GetSceneAnchorPosesJob {
        implements {
            crate::Unity::Jobs::IJobFor,
        }
        fields {
            pub Locatables: crate::Unity::Collections::NativeArray_1<crate::GlobalNamespace::OVRLocatable>,
            pub Poses: crate::Unity::Collections::NativeArray_1<crate::GlobalNamespace::OVRLocatable_TrackingSpacePose>,
        }
        methods {
            inst fn Unity_Jobs_IJobFor_Execute(index: i32) = "Unity.Jobs.IJobFor.Execute";
        }
    }
}
#[cfg(feature = "cordl_class_OVRLocatable+GetSpatialAnchorPosesJob")]
cordl_type! {
    #[il2cpp("", "OVRLocatable/GetSpatialAnchorPosesJob", feature = "OVRLocatable+GetSpatialAnchorPosesJob")]
    struct OVRLocatable_GetSpatialAnchorPosesJob {
        implements {
            crate::Unity::Jobs::IJobFor,
        }
        fields {
            pub Locatables: crate::Unity::Collections::NativeArray_1<crate::GlobalNamespace::OVRLocatable>,
            pub Poses: crate::Unity::Collections::NativeArray_1<crate::GlobalNamespace::OVRLocatable_TrackingSpacePose>,
        }
        methods {
            inst fn Unity_Jobs_IJobFor_Execute(index: i32) = "Unity.Jobs.IJobFor.Execute";
        }
    }
}
#[cfg(feature = "cordl_class_OVRLocatable+SetLocalSpaceTransformsJob")]
cordl_type! {
    #[il2cpp("", "OVRLocatable/SetLocalSpaceTransformsJob", feature = "OVRLocatable+SetLocalSpaceTransformsJob")]
    struct OVRLocatable_SetLocalSpaceTransformsJob {
        implements {
            crate::UnityEngine::Jobs::IJobParallelForTransform,
        }
        fields {
            pub Poses: crate::Unity::Collections::NativeArray_1<crate::GlobalNamespace::OVRLocatable_TrackingSpacePose>,
        }
        methods {
            inst fn Execute(index: i32, transform: crate::UnityEngine::Jobs::TransformAccess);
        }
    }
}
#[cfg(feature = "cordl_class_OVRLocatable+SetWorldSpaceTransformsJob")]
cordl_type! {
    #[il2cpp("", "OVRLocatable/SetWorldSpaceTransformsJob", feature = "OVRLocatable+SetWorldSpaceTransformsJob")]
    struct OVRLocatable_SetWorldSpaceTransformsJob {
        implements {
            crate::UnityEngine::Jobs::IJobParallelForTransform,
        }
        fields {
            pub Poses: crate::Unity::Collections::NativeArray_1<crate::GlobalNamespace::OVRLocatable_TrackingSpacePose>,
        }
        methods {
            inst fn UnityEngine_Jobs_IJobParallelForTransform_Execute(index: i32, transform: crate::UnityEngine::Jobs::TransformAccess) = "UnityEngine.Jobs.IJobParallelForTransform.Execute";
        }
    }
}
#[cfg(feature = "cordl_class_OVRLocatable+TrackingSpacePose")]
cordl_type! {
    #[il2cpp("", "OVRLocatable/TrackingSpacePose", feature = "OVRLocatable+TrackingSpacePose")]
    struct OVRLocatable_TrackingSpacePose {
        fields {
            pub _Position_k__BackingField: crate::System::Nullable_1<crate::UnityEngine::Vector3>,
            pub _Rotation_k__BackingField: crate::System::Nullable_1<crate::UnityEngine::Quaternion>,
            pub Flags: crate::GlobalNamespace::OVRPlugin_SpaceLocationFlags,
        }
        consts {
            localToWorldPoseDeprecationMessage: &'static str = "Using this method after \\'await locatable.SetEnabledAsync(true);\\' is error-prone. OVRTask finishes the execution before OVRCameraRig.Update(), so camera will still use a pose from the previous frame. This results in descrepancy when localizing anchors against the stale camera pose.\\nUse an overload with the \\'trackingSpaceToWorldSpaceTransform\\' parameter instead.";
        }
        methods {
            inst fn ComputeWorldPosition_Camera0(camera: __il::Gc<crate::UnityEngine::Camera>) -> crate::System::Nullable_1<crate::UnityEngine::Vector3> = "ComputeWorldPosition";
            inst fn ComputeWorldPosition_Transform1(trackingSpaceToWorldSpaceTransform: __il::Gc<crate::UnityEngine::Transform>) -> crate::System::Nullable_1<crate::UnityEngine::Vector3> = "ComputeWorldPosition";
            inst fn ComputeWorldRotation_Camera0(camera: __il::Gc<crate::UnityEngine::Camera>) -> crate::System::Nullable_1<crate::UnityEngine::Quaternion> = "ComputeWorldRotation";
            inst fn ComputeWorldRotation_Transform1(trackingSpaceToWorldSpaceTransform: __il::Gc<crate::UnityEngine::Transform>) -> crate::System::Nullable_1<crate::UnityEngine::Quaternion> = "ComputeWorldRotation";
            inst fn _ctor(position: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion, flags: crate::GlobalNamespace::OVRPlugin_SpaceLocationFlags) = ".ctor";
            inst fn get_IsPositionTracked() -> bool;
            inst fn get_IsRotationTracked() -> bool;
            inst fn get_Position() -> crate::System::Nullable_1<crate::UnityEngine::Vector3>;
            inst fn get_Rotation() -> crate::System::Nullable_1<crate::UnityEngine::Quaternion>;
        }
    }
}
#[cfg(feature = "cordl_class_OVRLocatable+TransformPosesJob")]
cordl_type! {
    #[il2cpp("", "OVRLocatable/TransformPosesJob", feature = "OVRLocatable+TransformPosesJob")]
    struct OVRLocatable_TransformPosesJob {
        implements {
            crate::Unity::Jobs::IJobFor,
        }
        fields {
            pub Poses: crate::Unity::Collections::NativeArray_1<crate::GlobalNamespace::OVRLocatable_TrackingSpacePose>,
            pub Transform: crate::UnityEngine::Matrix4x4,
            pub Rotation: crate::UnityEngine::Quaternion,
        }
        methods {
            inst fn Unity_Jobs_IJobFor_Execute(index: i32) = "Unity.Jobs.IJobFor.Execute";
        }
    }
}
