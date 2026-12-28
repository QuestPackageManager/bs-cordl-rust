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
        Body_Root = 0i32,
        Body_Hips = 1i32,
        Body_SpineLower = 2i32,
        Body_SpineMiddle = 3i32,
        Body_SpineUpper = 4i32,
        Body_Chest = 5i32,
        Body_Neck = 6i32,
        Body_Head = 7i32,
        Body_LeftShoulder = 8i32,
        Body_LeftScapula = 9i32,
        Body_LeftArmUpper = 10i32,
        Body_LeftArmLower = 11i32,
        Body_LeftHandWristTwist = 12i32,
        Body_RightShoulder = 13i32,
        Body_RightScapula = 14i32,
        Body_RightArmUpper = 15i32,
        Body_RightArmLower = 16i32,
        Body_RightHandWristTwist = 17i32,
        Body_LeftHandPalm = 18i32,
        Body_LeftHandWrist = 19i32,
        Body_LeftHandThumbMetacarpal = 20i32,
        Body_LeftHandThumbProximal = 21i32,
        Body_LeftHandThumbDistal = 22i32,
        Body_LeftHandThumbTip = 23i32,
        Body_LeftHandIndexMetacarpal = 24i32,
        Body_LeftHandIndexProximal = 25i32,
        Body_LeftHandIndexIntermediate = 26i32,
        Body_LeftHandIndexDistal = 27i32,
        Body_LeftHandIndexTip = 28i32,
        Body_LeftHandMiddleMetacarpal = 29i32,
        Body_LeftHandMiddleProximal = 30i32,
        Body_LeftHandMiddleIntermediate = 31i32,
        Body_LeftHandMiddleDistal = 32i32,
        Body_LeftHandMiddleTip = 33i32,
        Body_LeftHandRingMetacarpal = 34i32,
        Body_LeftHandRingProximal = 35i32,
        Body_LeftHandRingIntermediate = 36i32,
        Body_LeftHandRingDistal = 37i32,
        Body_LeftHandRingTip = 38i32,
        Body_LeftHandLittleMetacarpal = 39i32,
        Body_LeftHandLittleProximal = 40i32,
        Body_LeftHandLittleIntermediate = 41i32,
        Body_LeftHandLittleDistal = 42i32,
        Body_LeftHandLittleTip = 43i32,
        Body_RightHandPalm = 44i32,
        Body_RightHandWrist = 45i32,
        Body_RightHandThumbMetacarpal = 46i32,
        Body_RightHandThumbProximal = 47i32,
        Body_RightHandThumbDistal = 48i32,
        Body_RightHandThumbTip = 49i32,
        Body_RightHandIndexMetacarpal = 50i32,
        Body_RightHandIndexProximal = 51i32,
        Body_RightHandIndexIntermediate = 52i32,
        Body_RightHandIndexDistal = 53i32,
        Body_RightHandIndexTip = 54i32,
        Body_RightHandMiddleMetacarpal = 55i32,
        Body_RightHandMiddleProximal = 56i32,
        Body_RightHandMiddleIntermediate = 57i32,
        Body_RightHandMiddleDistal = 58i32,
        Body_RightHandMiddleTip = 59i32,
        Body_RightHandRingMetacarpal = 60i32,
        Body_RightHandRingProximal = 61i32,
        Body_RightHandRingIntermediate = 62i32,
        Body_RightHandRingDistal = 63i32,
        Body_RightHandRingTip = 64i32,
        Body_RightHandLittleMetacarpal = 65i32,
        Body_RightHandLittleProximal = 66i32,
        Body_RightHandLittleIntermediate = 67i32,
        Body_RightHandLittleDistal = 68i32,
        Body_RightHandLittleTip = 69i32,
        Body_End = 70i32,
        FullBody_LeftLowerLeg = 71i32,
        FullBody_LeftFootAnkleTwist = 72i32,
        FullBody_LeftFootAnkle = 73i32,
        FullBody_LeftFootSubtalar = 74i32,
        FullBody_LeftFootTransverse = 75i32,
        FullBody_LeftFootBall = 76i32,
        FullBody_RightUpperLeg = 77i32,
        FullBody_RightLowerLeg = 78i32,
        FullBody_RightFootAnkleTwist = 79i32,
        FullBody_RightFootAnkle = 80i32,
        FullBody_RightFootSubtalar = 81i32,
        FullBody_RightFootTransverse = 82i32,
        FullBody_RightFootBall = 83i32,
        FullBody_End = 84i32,
        Invalid = -1i32,
        ;
        Body_Start = Body_Root,
        FullBody_Root = Body_Root,
        FullBody_Start = Body_Root,
        Hand_Start = Body_Root,
        Hand_WristRoot = Body_Root,
        XRHand_Palm = Body_Root,
        XRHand_Start = Body_Root,
        FullBody_Hips = Body_Hips,
        Hand_ForearmStub = Body_Hips,
        XRHand_Wrist = Body_Hips,
        FullBody_SpineLower = Body_SpineLower,
        Hand_Thumb0 = Body_SpineLower,
        XRHand_ThumbMetacarpal = Body_SpineLower,
        FullBody_SpineMiddle = Body_SpineMiddle,
        Hand_Thumb1 = Body_SpineMiddle,
        XRHand_ThumbProximal = Body_SpineMiddle,
        FullBody_SpineUpper = Body_SpineUpper,
        Hand_Thumb2 = Body_SpineUpper,
        XRHand_ThumbDistal = Body_SpineUpper,
        FullBody_Chest = Body_Chest,
        Hand_Thumb3 = Body_Chest,
        XRHand_ThumbTip = Body_Chest,
        FullBody_Neck = Body_Neck,
        Hand_Index1 = Body_Neck,
        XRHand_IndexMetacarpal = Body_Neck,
        FullBody_Head = Body_Head,
        Hand_Index2 = Body_Head,
        XRHand_IndexProximal = Body_Head,
        FullBody_LeftShoulder = Body_LeftShoulder,
        Hand_Index3 = Body_LeftShoulder,
        XRHand_IndexIntermediate = Body_LeftShoulder,
        FullBody_LeftScapula = Body_LeftScapula,
        Hand_Middle1 = Body_LeftScapula,
        XRHand_IndexDistal = Body_LeftScapula,
        FullBody_LeftArmUpper = Body_LeftArmUpper,
        Hand_Middle2 = Body_LeftArmUpper,
        XRHand_IndexTip = Body_LeftArmUpper,
        FullBody_LeftArmLower = Body_LeftArmLower,
        Hand_Middle3 = Body_LeftArmLower,
        XRHand_MiddleMetacarpal = Body_LeftArmLower,
        FullBody_LeftHandWristTwist = Body_LeftHandWristTwist,
        Hand_Ring1 = Body_LeftHandWristTwist,
        XRHand_MiddleProximal = Body_LeftHandWristTwist,
        FullBody_RightShoulder = Body_RightShoulder,
        Hand_Ring2 = Body_RightShoulder,
        XRHand_MiddleIntermediate = Body_RightShoulder,
        FullBody_RightScapula = Body_RightScapula,
        Hand_Ring3 = Body_RightScapula,
        XRHand_MiddleDistal = Body_RightScapula,
        FullBody_RightArmUpper = Body_RightArmUpper,
        Hand_Pinky0 = Body_RightArmUpper,
        XRHand_MiddleTip = Body_RightArmUpper,
        FullBody_RightArmLower = Body_RightArmLower,
        Hand_Pinky1 = Body_RightArmLower,
        XRHand_RingMetacarpal = Body_RightArmLower,
        FullBody_RightHandWristTwist = Body_RightHandWristTwist,
        Hand_Pinky2 = Body_RightHandWristTwist,
        XRHand_RingProximal = Body_RightHandWristTwist,
        FullBody_LeftHandPalm = Body_LeftHandPalm,
        Hand_Pinky3 = Body_LeftHandPalm,
        XRHand_RingIntermediate = Body_LeftHandPalm,
        FullBody_LeftHandWrist = Body_LeftHandWrist,
        Hand_MaxSkinnable = Body_LeftHandWrist,
        Hand_ThumbTip = Body_LeftHandWrist,
        XRHand_RingDistal = Body_LeftHandWrist,
        FullBody_LeftHandThumbMetacarpal = Body_LeftHandThumbMetacarpal,
        Hand_IndexTip = Body_LeftHandThumbMetacarpal,
        XRHand_RingTip = Body_LeftHandThumbMetacarpal,
        FullBody_LeftHandThumbProximal = Body_LeftHandThumbProximal,
        Hand_MiddleTip = Body_LeftHandThumbProximal,
        XRHand_LittleMetacarpal = Body_LeftHandThumbProximal,
        FullBody_LeftHandThumbDistal = Body_LeftHandThumbDistal,
        Hand_RingTip = Body_LeftHandThumbDistal,
        XRHand_LittleProximal = Body_LeftHandThumbDistal,
        FullBody_LeftHandThumbTip = Body_LeftHandThumbTip,
        Hand_PinkyTip = Body_LeftHandThumbTip,
        XRHand_LittleIntermediate = Body_LeftHandThumbTip,
        FullBody_LeftHandIndexMetacarpal = Body_LeftHandIndexMetacarpal,
        Hand_End = Body_LeftHandIndexMetacarpal,
        XRHand_LittleDistal = Body_LeftHandIndexMetacarpal,
        FullBody_LeftHandIndexProximal = Body_LeftHandIndexProximal,
        XRHand_LittleTip = Body_LeftHandIndexProximal,
        FullBody_LeftHandIndexIntermediate = Body_LeftHandIndexIntermediate,
        XRHand_End = Body_LeftHandIndexIntermediate,
        XRHand_Max = Body_LeftHandIndexIntermediate,
        FullBody_LeftHandIndexDistal = Body_LeftHandIndexDistal,
        FullBody_LeftHandIndexTip = Body_LeftHandIndexTip,
        FullBody_LeftHandMiddleMetacarpal = Body_LeftHandMiddleMetacarpal,
        FullBody_LeftHandMiddleProximal = Body_LeftHandMiddleProximal,
        FullBody_LeftHandMiddleIntermediate = Body_LeftHandMiddleIntermediate,
        FullBody_LeftHandMiddleDistal = Body_LeftHandMiddleDistal,
        FullBody_LeftHandMiddleTip = Body_LeftHandMiddleTip,
        FullBody_LeftHandRingMetacarpal = Body_LeftHandRingMetacarpal,
        FullBody_LeftHandRingProximal = Body_LeftHandRingProximal,
        FullBody_LeftHandRingIntermediate = Body_LeftHandRingIntermediate,
        FullBody_LeftHandRingDistal = Body_LeftHandRingDistal,
        FullBody_LeftHandRingTip = Body_LeftHandRingTip,
        FullBody_LeftHandLittleMetacarpal = Body_LeftHandLittleMetacarpal,
        FullBody_LeftHandLittleProximal = Body_LeftHandLittleProximal,
        FullBody_LeftHandLittleIntermediate = Body_LeftHandLittleIntermediate,
        FullBody_LeftHandLittleDistal = Body_LeftHandLittleDistal,
        FullBody_LeftHandLittleTip = Body_LeftHandLittleTip,
        FullBody_RightHandPalm = Body_RightHandPalm,
        FullBody_RightHandWrist = Body_RightHandWrist,
        FullBody_RightHandThumbMetacarpal = Body_RightHandThumbMetacarpal,
        FullBody_RightHandThumbProximal = Body_RightHandThumbProximal,
        FullBody_RightHandThumbDistal = Body_RightHandThumbDistal,
        FullBody_RightHandThumbTip = Body_RightHandThumbTip,
        FullBody_RightHandIndexMetacarpal = Body_RightHandIndexMetacarpal,
        FullBody_RightHandIndexProximal = Body_RightHandIndexProximal,
        FullBody_RightHandIndexIntermediate = Body_RightHandIndexIntermediate,
        FullBody_RightHandIndexDistal = Body_RightHandIndexDistal,
        FullBody_RightHandIndexTip = Body_RightHandIndexTip,
        FullBody_RightHandMiddleMetacarpal = Body_RightHandMiddleMetacarpal,
        FullBody_RightHandMiddleProximal = Body_RightHandMiddleProximal,
        FullBody_RightHandMiddleIntermediate = Body_RightHandMiddleIntermediate,
        FullBody_RightHandMiddleDistal = Body_RightHandMiddleDistal,
        FullBody_RightHandMiddleTip = Body_RightHandMiddleTip,
        FullBody_RightHandRingMetacarpal = Body_RightHandRingMetacarpal,
        FullBody_RightHandRingProximal = Body_RightHandRingProximal,
        FullBody_RightHandRingIntermediate = Body_RightHandRingIntermediate,
        FullBody_RightHandRingDistal = Body_RightHandRingDistal,
        FullBody_RightHandRingTip = Body_RightHandRingTip,
        FullBody_RightHandLittleMetacarpal = Body_RightHandLittleMetacarpal,
        FullBody_RightHandLittleProximal = Body_RightHandLittleProximal,
        FullBody_RightHandLittleIntermediate = Body_RightHandLittleIntermediate,
        FullBody_RightHandLittleDistal = Body_RightHandLittleDistal,
        FullBody_RightHandLittleTip = Body_RightHandLittleTip,
        FullBody_LeftUpperLeg = Body_End,
        Max = FullBody_End,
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
        HandLeft = 0i32,
        HandRight = 1i32,
        Body = 2i32,
        FullBody = 3i32,
        XRHandLeft = 4i32,
        XRHandRight = 5i32,
        None = -1i32,
    }
}
