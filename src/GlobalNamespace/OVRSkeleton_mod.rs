use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRSkeleton")]
cordl_type! {
    #[il2cpp("", "OVRSkeleton", feature = "OVRSkeleton")]
    class OVRSkeleton: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _skeletonType: crate::GlobalNamespace::OVRSkeleton_SkeletonType,
            pub _dataProvider: __il::Gc<crate::GlobalNamespace::OVRSkeleton_IOVRSkeletonDataProvider>,
            pub _updateRootPose: bool,
            pub _updateRootScale: bool,
            pub _enablePhysicsCapsules: bool,
            pub _applyBoneTranslations: bool,
            pub _bonesGO: __il::Gc<crate::UnityEngine::GameObject>,
            pub _bindPosesGO: __il::Gc<crate::UnityEngine::GameObject>,
            pub _capsulesGO: __il::Gc<crate::UnityEngine::GameObject>,
            pub _bones: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::OVRBone>>>,
            pub _bindPoses: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::OVRBone>>>,
            pub _capsules: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::OVRBoneCapsule>>>,
            pub _skeleton: crate::GlobalNamespace::OVRPlugin_Skeleton2,
            pub wristFixupRotation: crate::UnityEngine::Quaternion,
            pub _IsInitialized_k__BackingField: bool,
            pub _IsDataValid_k__BackingField: bool,
            pub _IsDataHighConfidence_k__BackingField: bool,
            pub _Bones_k__BackingField: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::GlobalNamespace::OVRBone>>>,
            pub _BindPoses_k__BackingField: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::GlobalNamespace::OVRBone>>>,
            pub _Capsules_k__BackingField: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::GlobalNamespace::OVRBoneCapsule>>>,
            pub _SkeletonChangedCount_k__BackingField: i32,
        }
        types {
            #[cfg(feature = "OVRSkeleton+BoneId")]
            pub BoneId = crate::GlobalNamespace::OVRSkeleton_BoneId;
            #[cfg(feature = "OVRSkeleton+IOVRSkeletonDataProvider")]
            IOVRSkeletonDataProvider = crate::GlobalNamespace::OVRSkeleton_IOVRSkeletonDataProvider;
            #[cfg(feature = "OVRSkeleton+SkeletonPoseData")]
            pub SkeletonPoseData = crate::GlobalNamespace::OVRSkeleton_SkeletonPoseData;
            #[cfg(feature = "OVRSkeleton+SkeletonType")]
            pub SkeletonType = crate::GlobalNamespace::OVRSkeleton_SkeletonType;
        }
        methods {
            virtual(5) fn Awake();
            static fn BoneLabelFromBoneId(skeletonType: crate::GlobalNamespace::OVRSkeleton_SkeletonType, boneId: crate::GlobalNamespace::OVRSkeleton_BoneId) -> __il::Gc<__il::Il2CppString>;
            inst fn FixedUpdate();
            virtual(7) fn GetBoneTransform(boneId: crate::GlobalNamespace::OVRSkeleton_BoneId) -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn GetCurrentEndBoneId() -> crate::GlobalNamespace::OVRSkeleton_BoneId;
            inst fn GetCurrentMaxSkinnableBoneId() -> crate::GlobalNamespace::OVRSkeleton_BoneId;
            inst fn GetCurrentNumBones() -> i32;
            inst fn GetCurrentNumSkinnableBones() -> i32;
            inst fn GetCurrentStartBoneId() -> crate::GlobalNamespace::OVRSkeleton_BoneId;
            inst fn GetRequiredBodyJointSet() -> crate::GlobalNamespace::OVRPlugin_BodyJointSet;
            inst fn GetSkeletonType() -> crate::GlobalNamespace::OVRSkeleton_SkeletonType;
            inst fn Initialize();
            virtual(9) fn InitializeBindPose();
            virtual(8) fn InitializeBones();
            inst fn InitializeCapsules();
            static fn IsBodySkeleton(_cordl_type: crate::GlobalNamespace::OVRSkeleton_SkeletonType) -> bool;
            static fn IsHandSkeleton(_cordl_type: crate::GlobalNamespace::OVRSkeleton_SkeletonType) -> bool;
            inst fn IsValidBone(bone: crate::GlobalNamespace::OVRSkeleton_BoneId) -> bool;
            ctor fn New();
            inst fn SearchSkeletonDataProvider() -> __il::Gc<crate::GlobalNamespace::OVRSkeleton_IOVRSkeletonDataProvider>;
            virtual(4) fn SetSkeletonType(_cordl_type: crate::GlobalNamespace::OVRSkeleton_SkeletonType);
            inst fn ShouldInitialize() -> bool;
            virtual(6) fn Start();
            virtual(10) fn Update();
            inst fn UpdateSkeleton();
            inst fn _ctor() = ".ctor";
            inst fn get_BindPoses() -> __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::GlobalNamespace::OVRBone>>>;
            inst fn get_Bones() -> __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::GlobalNamespace::OVRBone>>>;
            inst fn get_Capsules() -> __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::GlobalNamespace::OVRBoneCapsule>>>;
            inst fn get_IsDataHighConfidence() -> bool;
            inst fn get_IsDataValid() -> bool;
            inst fn get_IsInitialized() -> bool;
            inst fn get_SkeletonChangedCount() -> i32;
            inst fn set_BindPoses(value: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::GlobalNamespace::OVRBone>>>);
            inst fn set_Bones(value: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::GlobalNamespace::OVRBone>>>);
            inst fn set_Capsules(value: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::GlobalNamespace::OVRBoneCapsule>>>);
            inst fn set_IsDataHighConfidence(value: bool);
            inst fn set_IsDataValid(value: bool);
            inst fn set_IsInitialized(value: bool);
            inst fn set_SkeletonChangedCount(value: i32);
        }
    }
}
#[cfg(feature = "cordl_class_OVRSkeleton+BoneId")]
cordl_type! {
    #[il2cpp("", "OVRSkeleton/BoneId")]
    enum OVRSkeleton_BoneId: i32 {
        Body_Chest = 5i32,
        Body_End = 70i32,
        Body_Head = 7i32,
        Body_Hips = 1i32,
        Body_LeftArmLower = 11i32,
        Body_LeftArmUpper = 10i32,
        Body_LeftHandIndexDistal = 27i32,
        Body_LeftHandIndexIntermediate = 26i32,
        Body_LeftHandIndexMetacarpal = 24i32,
        Body_LeftHandIndexProximal = 25i32,
        Body_LeftHandIndexTip = 28i32,
        Body_LeftHandLittleDistal = 42i32,
        Body_LeftHandLittleIntermediate = 41i32,
        Body_LeftHandLittleMetacarpal = 39i32,
        Body_LeftHandLittleProximal = 40i32,
        Body_LeftHandLittleTip = 43i32,
        Body_LeftHandMiddleDistal = 32i32,
        Body_LeftHandMiddleIntermediate = 31i32,
        Body_LeftHandMiddleMetacarpal = 29i32,
        Body_LeftHandMiddleProximal = 30i32,
        Body_LeftHandMiddleTip = 33i32,
        Body_LeftHandPalm = 18i32,
        Body_LeftHandRingDistal = 37i32,
        Body_LeftHandRingIntermediate = 36i32,
        Body_LeftHandRingMetacarpal = 34i32,
        Body_LeftHandRingProximal = 35i32,
        Body_LeftHandRingTip = 38i32,
        Body_LeftHandThumbDistal = 22i32,
        Body_LeftHandThumbMetacarpal = 20i32,
        Body_LeftHandThumbProximal = 21i32,
        Body_LeftHandThumbTip = 23i32,
        Body_LeftHandWrist = 19i32,
        Body_LeftHandWristTwist = 12i32,
        Body_LeftScapula = 9i32,
        Body_LeftShoulder = 8i32,
        Body_Neck = 6i32,
        Body_RightArmLower = 16i32,
        Body_RightArmUpper = 15i32,
        Body_RightHandIndexDistal = 53i32,
        Body_RightHandIndexIntermediate = 52i32,
        Body_RightHandIndexMetacarpal = 50i32,
        Body_RightHandIndexProximal = 51i32,
        Body_RightHandIndexTip = 54i32,
        Body_RightHandLittleDistal = 68i32,
        Body_RightHandLittleIntermediate = 67i32,
        Body_RightHandLittleMetacarpal = 65i32,
        Body_RightHandLittleProximal = 66i32,
        Body_RightHandLittleTip = 69i32,
        Body_RightHandMiddleDistal = 58i32,
        Body_RightHandMiddleIntermediate = 57i32,
        Body_RightHandMiddleMetacarpal = 55i32,
        Body_RightHandMiddleProximal = 56i32,
        Body_RightHandMiddleTip = 59i32,
        Body_RightHandPalm = 44i32,
        Body_RightHandRingDistal = 63i32,
        Body_RightHandRingIntermediate = 62i32,
        Body_RightHandRingMetacarpal = 60i32,
        Body_RightHandRingProximal = 61i32,
        Body_RightHandRingTip = 64i32,
        Body_RightHandThumbDistal = 48i32,
        Body_RightHandThumbMetacarpal = 46i32,
        Body_RightHandThumbProximal = 47i32,
        Body_RightHandThumbTip = 49i32,
        Body_RightHandWrist = 45i32,
        Body_RightHandWristTwist = 17i32,
        Body_RightScapula = 14i32,
        Body_RightShoulder = 13i32,
        Body_Root = 0i32,
        Body_SpineLower = 2i32,
        Body_SpineMiddle = 3i32,
        Body_SpineUpper = 4i32,
        FullBody_End = 84i32,
        FullBody_LeftFootAnkle = 73i32,
        FullBody_LeftFootAnkleTwist = 72i32,
        FullBody_LeftFootBall = 76i32,
        FullBody_LeftFootSubtalar = 74i32,
        FullBody_LeftFootTransverse = 75i32,
        FullBody_LeftLowerLeg = 71i32,
        FullBody_RightFootAnkle = 80i32,
        FullBody_RightFootAnkleTwist = 79i32,
        FullBody_RightFootBall = 83i32,
        FullBody_RightFootSubtalar = 81i32,
        FullBody_RightFootTransverse = 82i32,
        FullBody_RightLowerLeg = 78i32,
        FullBody_RightUpperLeg = 77i32,
        Invalid = -1i32,
    }
}
#[cfg(feature = "cordl_class_OVRSkeleton+IOVRSkeletonDataProvider")]
cordl_type! {
    #[il2cpp("", "OVRSkeleton/IOVRSkeletonDataProvider", feature = "OVRSkeleton+IOVRSkeletonDataProvider")]
    interface OVRSkeleton_IOVRSkeletonDataProvider, contract = OVRSkeleton_IOVRSkeletonDataProvider_Methods {
        methods {
            virtual(1) fn GetSkeletonPoseData() -> crate::GlobalNamespace::OVRSkeleton_SkeletonPoseData;
            virtual(0) fn GetSkeletonType() -> crate::GlobalNamespace::OVRSkeleton_SkeletonType;
            virtual(2) fn get_enabled() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_OVRSkeleton+SkeletonPoseData")]
cordl_type! {
    #[il2cpp("", "OVRSkeleton/SkeletonPoseData", feature = "OVRSkeleton+SkeletonPoseData")]
    struct OVRSkeleton_SkeletonPoseData {
        fields {
            pub _RootPose_k__BackingField: crate::GlobalNamespace::OVRPlugin_Posef,
            pub _RootScale_k__BackingField: f32,
            pub _BoneRotations_k__BackingField: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::OVRPlugin_Quatf>>,
            pub _IsDataValid_k__BackingField: bool,
            pub _IsDataHighConfidence_k__BackingField: bool,
            pub _BoneTranslations_k__BackingField: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::OVRPlugin_Vector3f>>,
            pub _SkeletonChangedCount_k__BackingField: i32,
        }
        methods {
            inst fn get_BoneRotations() -> __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::OVRPlugin_Quatf>>;
            inst fn get_BoneTranslations() -> __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::OVRPlugin_Vector3f>>;
            inst fn get_IsDataHighConfidence() -> bool;
            inst fn get_IsDataValid() -> bool;
            inst fn get_RootPose() -> crate::GlobalNamespace::OVRPlugin_Posef;
            inst fn get_RootScale() -> f32;
            inst fn get_SkeletonChangedCount() -> i32;
            inst fn set_BoneRotations(value: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::OVRPlugin_Quatf>>);
            inst fn set_BoneTranslations(value: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::OVRPlugin_Vector3f>>);
            inst fn set_IsDataHighConfidence(value: bool);
            inst fn set_IsDataValid(value: bool);
            inst fn set_RootPose(value: crate::GlobalNamespace::OVRPlugin_Posef);
            inst fn set_RootScale(value: f32);
            inst fn set_SkeletonChangedCount(value: i32);
        }
    }
}
#[cfg(feature = "cordl_class_OVRSkeleton+SkeletonType")]
cordl_type! {
    #[il2cpp("", "OVRSkeleton/SkeletonType")]
    enum OVRSkeleton_SkeletonType: i32 {
        Body = 2i32,
        FullBody = 3i32,
        HandLeft = 0i32,
        HandRight = 1i32,
        None = -1i32,
        XRHandLeft = 4i32,
        XRHandRight = 5i32,
    }
}
