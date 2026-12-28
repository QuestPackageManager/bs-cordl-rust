use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRUnityHumanoidSkeletonRetargeter")]
cordl_type! {
    #[il2cpp("", "OVRUnityHumanoidSkeletonRetargeter", feature = "OVRUnityHumanoidSkeletonRetargeter")]
    class OVRUnityHumanoidSkeletonRetargeter: crate::GlobalNamespace::OVRSkeleton, marker = UnityObject {
        fields {
            pub _sourceSkeletonData: __il::Gc<crate::GlobalNamespace::OVRUnityHumanoidSkeletonRetargeter_OVRSkeletonMetadata>,
            pub _sourceSkeletonTPoseData: __il::Gc<crate::GlobalNamespace::OVRUnityHumanoidSkeletonRetargeter_OVRSkeletonMetadata>,
            pub _targetSkeletonData: __il::Gc<crate::GlobalNamespace::OVRUnityHumanoidSkeletonRetargeter_OVRSkeletonMetadata>,
            pub _animatorTargetSkeleton: __il::Gc<crate::UnityEngine::Animator>,
            pub _customBoneIdToHumanBodyBone: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::GlobalNamespace::OVRSkeleton_BoneId, crate::UnityEngine::HumanBodyBones>>,
            pub _targetTPoseRotations: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::UnityEngine::HumanBodyBones, crate::UnityEngine::Quaternion>>,
            pub _targetTPoseTransformDup: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::UnityEngine::HumanBodyBones, __il::Gc<crate::UnityEngine::Transform>>>,
            pub _lastSkelChangeCount: i32,
            pub _lastTrackedScale: crate::UnityEngine::Vector3,
            pub _adjustments: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::OVRUnityHumanoidSkeletonRetargeter_JointAdjustment>>>,
            pub _fullBodySectionsToAlign: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::OVRUnityHumanoidSkeletonRetargeter_OVRHumanBodyBonesMappings_BodySection>>,
            pub _bodySectionsToAlign: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::OVRUnityHumanoidSkeletonRetargeter_OVRHumanBodyBonesMappings_BodySection>>,
            pub _fullBodySectionToPosition: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::OVRUnityHumanoidSkeletonRetargeter_OVRHumanBodyBonesMappings_BodySection>>,
            pub _bodySectionToPosition: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::OVRUnityHumanoidSkeletonRetargeter_OVRHumanBodyBonesMappings_BodySection>>,
            pub _updateType: crate::GlobalNamespace::OVRUnityHumanoidSkeletonRetargeter_UpdateType,
            pub _bodyBonesMappingInterface: __il::Gc<crate::GlobalNamespace::OVRHumanBodyBonesMappingsInterface>,
        }
        types {
            #[cfg(feature = "OVRUnityHumanoidSkeletonRetargeter+JointAdjustment")]
            pub JointAdjustment = crate::GlobalNamespace::OVRUnityHumanoidSkeletonRetargeter_JointAdjustment;
            #[cfg(feature = "OVRUnityHumanoidSkeletonRetargeter+OVRHumanBodyBonesMappings")]
            pub OVRHumanBodyBonesMappings = crate::GlobalNamespace::OVRUnityHumanoidSkeletonRetargeter_OVRHumanBodyBonesMappings;
            #[cfg(feature = "OVRUnityHumanoidSkeletonRetargeter+OVRSkeletonMetadata")]
            pub OVRSkeletonMetadata = crate::GlobalNamespace::OVRUnityHumanoidSkeletonRetargeter_OVRSkeletonMetadata;
            #[cfg(feature = "OVRUnityHumanoidSkeletonRetargeter+UpdateType")]
            pub UpdateType = crate::GlobalNamespace::OVRUnityHumanoidSkeletonRetargeter_UpdateType;
        }
        methods {
            inst fn AdjustCustomBoneIdToHumanBodyBoneMapping();
            inst fn AlignHierarchies(transformToAlign: __il::Gc<crate::UnityEngine::Transform>, referenceTransform: __il::Gc<crate::UnityEngine::Transform>);
            inst fn AlignTargetWithSource();
            inst fn ComputeOffsetsUsingSkeletonComponent();
            inst fn CopyBoneIdToHumanBodyBoneMapping();
            inst fn CreateCustomBoneIdToHumanBodyBoneMapping();
            inst fn CreateDuplicateTransformHierarchy(transformFromOriginalHierarchy: __il::Gc<crate::UnityEngine::Transform>) -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn FindAdjustment(boneId: crate::UnityEngine::HumanBodyBones) -> __il::Gc<crate::GlobalNamespace::OVRUnityHumanoidSkeletonRetargeter_JointAdjustment>;
            inst fn FindHumanBodyBoneFromTransform(candidateTransform: __il::Gc<crate::UnityEngine::Transform>) -> crate::UnityEngine::HumanBodyBones;
            static fn IsBodySectionInArray(bodySectionToCheck: crate::GlobalNamespace::OVRUnityHumanoidSkeletonRetargeter_OVRHumanBodyBonesMappings_BodySection, sectionArrayToCheck: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::OVRUnityHumanoidSkeletonRetargeter_OVRHumanBodyBonesMappings_BodySection>>) -> bool;
            ctor fn New();
            inst fn OffsetComputationNeededThisFrame() -> bool;
            virtual(11) fn OnValidate();
            inst fn PrecomputeAllRotationTweaks();
            inst fn RecomputeSkeletalOffsetsIfNecessary();
            inst fn RemoveMappingCorrespondingToHumanBodyBone(boneId: crate::UnityEngine::HumanBodyBones);
            inst fn ShouldRunUpdateThisFrame() -> bool;
            virtual(6) fn Start();
            inst fn StoreTTargetPoseRotations();
            virtual(10) fn Update();
            static fn ValidateGameObjectForUnityHumanoidRetargeting(go: __il::Gc<crate::UnityEngine::GameObject>);
            inst fn _ctor() = ".ctor";
            inst fn get_Adjustments() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::OVRUnityHumanoidSkeletonRetargeter_JointAdjustment>>>;
            inst fn get_AnimatorTargetSkeleton() -> __il::Gc<crate::UnityEngine::Animator>;
            inst fn get_BodyBoneMappingsInterface() -> __il::Gc<crate::GlobalNamespace::OVRHumanBodyBonesMappingsInterface>;
            inst fn get_BodySectionToPosition() -> __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::OVRUnityHumanoidSkeletonRetargeter_OVRHumanBodyBonesMappings_BodySection>>;
            inst fn get_BodySectionsToAlign() -> __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::OVRUnityHumanoidSkeletonRetargeter_OVRHumanBodyBonesMappings_BodySection>>;
            inst fn get_CustomBoneIdToHumanBodyBone() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::GlobalNamespace::OVRSkeleton_BoneId, crate::UnityEngine::HumanBodyBones>>;
            inst fn get_FullBodySectionToPosition() -> __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::OVRUnityHumanoidSkeletonRetargeter_OVRHumanBodyBonesMappings_BodySection>>;
            inst fn get_FullBodySectionsToAlign() -> __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::OVRUnityHumanoidSkeletonRetargeter_OVRHumanBodyBonesMappings_BodySection>>;
            inst fn get_SourceSkeletonData() -> __il::Gc<crate::GlobalNamespace::OVRUnityHumanoidSkeletonRetargeter_OVRSkeletonMetadata>;
            inst fn get_SourceSkeletonTPoseData() -> __il::Gc<crate::GlobalNamespace::OVRUnityHumanoidSkeletonRetargeter_OVRSkeletonMetadata>;
            inst fn get_TargetSkeletonData() -> __il::Gc<crate::GlobalNamespace::OVRUnityHumanoidSkeletonRetargeter_OVRSkeletonMetadata>;
            inst fn get_TargetTPoseRotations() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::UnityEngine::HumanBodyBones, crate::UnityEngine::Quaternion>>;
            inst fn set_BodyBoneMappingsInterface(value: __il::Gc<crate::GlobalNamespace::OVRHumanBodyBonesMappingsInterface>);
        }
    }
}
#[cfg(feature = "cordl_class_OVRUnityHumanoidSkeletonRetargeter+JointAdjustment")]
cordl_type! {
    #[il2cpp("", "OVRUnityHumanoidSkeletonRetargeter/JointAdjustment", feature = "OVRUnityHumanoidSkeletonRetargeter+JointAdjustment")]
    class OVRUnityHumanoidSkeletonRetargeter_JointAdjustment: __il::Il2CppObject {
        fields {
            pub Joint: crate::UnityEngine::HumanBodyBones,
            pub PositionChange: crate::UnityEngine::Vector3,
            pub RotationChange: crate::UnityEngine::Quaternion,
            pub RotationTweaks: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Quaternion>>,
            pub DisableRotationTransform: bool,
            pub DisablePositionTransform: bool,
            pub FullBodyBoneIdOverrideValue: crate::GlobalNamespace::OVRUnityHumanoidSkeletonRetargeter_OVRHumanBodyBonesMappings_FullBodyTrackingBoneId,
            pub BoneIdOverrideValue: crate::GlobalNamespace::OVRUnityHumanoidSkeletonRetargeter_OVRHumanBodyBonesMappings_BodyTrackingBoneId,
            pub _PrecomputedRotationTweaks_k__BackingField: crate::UnityEngine::Quaternion,
        }
        methods {
            ctor fn New();
            inst fn PrecomputeRotationTweaks();
            inst fn _ctor() = ".ctor";
            inst fn get_PrecomputedRotationTweaks() -> crate::UnityEngine::Quaternion;
            inst fn set_PrecomputedRotationTweaks(value: crate::UnityEngine::Quaternion);
        }
    }
}
#[cfg(feature = "cordl_class_OVRUnityHumanoidSkeletonRetargeter+OVRHumanBodyBonesMappings")]
cordl_type! {
    #[il2cpp("", "OVRUnityHumanoidSkeletonRetargeter/OVRHumanBodyBonesMappings", feature = "OVRUnityHumanoidSkeletonRetargeter+OVRHumanBodyBonesMappings")]
    class OVRUnityHumanoidSkeletonRetargeter_OVRHumanBodyBonesMappings: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::OVRHumanBodyBonesMappingsInterface,
        }
        types {
            #[cfg(feature = "OVRUnityHumanoidSkeletonRetargeter+OVRHumanBodyBonesMappings+BodySection")]
            pub BodySection = crate::GlobalNamespace::OVRUnityHumanoidSkeletonRetargeter_OVRHumanBodyBonesMappings_BodySection;
            #[cfg(feature = "OVRUnityHumanoidSkeletonRetargeter+OVRHumanBodyBonesMappings+BodyTrackingBoneId")]
            pub BodyTrackingBoneId = crate::GlobalNamespace::OVRUnityHumanoidSkeletonRetargeter_OVRHumanBodyBonesMappings_BodyTrackingBoneId;
            #[cfg(feature = "OVRUnityHumanoidSkeletonRetargeter+OVRHumanBodyBonesMappings+FullBodyTrackingBoneId")]
            pub FullBodyTrackingBoneId = crate::GlobalNamespace::OVRUnityHumanoidSkeletonRetargeter_OVRHumanBodyBonesMappings_FullBodyTrackingBoneId;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_GetBoneIdToHumanBodyBone() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::GlobalNamespace::OVRSkeleton_BoneId, crate::UnityEngine::HumanBodyBones>>;
            inst fn get_GetBoneIdToJointPair() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::GlobalNamespace::OVRSkeleton_BoneId, __il::Gc<crate::System::Tuple_2<crate::GlobalNamespace::OVRSkeleton_BoneId, crate::GlobalNamespace::OVRSkeleton_BoneId>>>>;
            inst fn get_GetBoneToBodySection() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::UnityEngine::HumanBodyBones, crate::GlobalNamespace::OVRUnityHumanoidSkeletonRetargeter_OVRHumanBodyBonesMappings_BodySection>>;
            inst fn get_GetBoneToJointPair() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::UnityEngine::HumanBodyBones, __il::Gc<crate::System::Tuple_2<crate::UnityEngine::HumanBodyBones, crate::UnityEngine::HumanBodyBones>>>>;
            inst fn get_GetFullBodyBoneIdToHumanBodyBone() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::GlobalNamespace::OVRSkeleton_BoneId, crate::UnityEngine::HumanBodyBones>>;
            inst fn get_GetFullBodyBoneIdToJointPair() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::GlobalNamespace::OVRSkeleton_BoneId, __il::Gc<crate::System::Tuple_2<crate::GlobalNamespace::OVRSkeleton_BoneId, crate::GlobalNamespace::OVRSkeleton_BoneId>>>>;
        }
    }
}
#[cfg(
    feature = "cordl_class_OVRUnityHumanoidSkeletonRetargeter+OVRHumanBodyBonesMappings+BodySection"
)]
cordl_type! {
    #[il2cpp("", "OVRUnityHumanoidSkeletonRetargeter/OVRHumanBodyBonesMappings/BodySection")]
    enum OVRUnityHumanoidSkeletonRetargeter_OVRHumanBodyBonesMappings_BodySection: i32 {
        LeftLeg = 0i32,
        LeftFoot = 1i32,
        RightLeg = 2i32,
        RightFoot = 3i32,
        LeftArm = 4i32,
        LeftHand = 5i32,
        RightArm = 6i32,
        RightHand = 7i32,
        Hips = 8i32,
        Back = 9i32,
        Neck = 10i32,
        Head = 11i32,
    }
}
#[cfg(
    feature = "cordl_class_OVRUnityHumanoidSkeletonRetargeter+OVRHumanBodyBonesMappings+BodyTrackingBoneId"
)]
cordl_type! {
    #[il2cpp("", "OVRUnityHumanoidSkeletonRetargeter/OVRHumanBodyBonesMappings/BodyTrackingBoneId")]
    enum OVRUnityHumanoidSkeletonRetargeter_OVRHumanBodyBonesMappings_BodyTrackingBoneId: i32 {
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
        NoOverride = 71i32,
        Remove = 72i32,
        ;
        Body_Start = Body_Root,
    }
}
#[cfg(
    feature = "cordl_class_OVRUnityHumanoidSkeletonRetargeter+OVRHumanBodyBonesMappings+FullBodyTrackingBoneId"
)]
cordl_type! {
    #[il2cpp("", "OVRUnityHumanoidSkeletonRetargeter/OVRHumanBodyBonesMappings/FullBodyTrackingBoneId")]
    enum OVRUnityHumanoidSkeletonRetargeter_OVRHumanBodyBonesMappings_FullBodyTrackingBoneId: i32 {
        FullBody_Root = 0i32,
        FullBody_Hips = 1i32,
        FullBody_SpineLower = 2i32,
        FullBody_SpineMiddle = 3i32,
        FullBody_SpineUpper = 4i32,
        FullBody_Chest = 5i32,
        FullBody_Neck = 6i32,
        FullBody_Head = 7i32,
        FullBody_LeftShoulder = 8i32,
        FullBody_LeftScapula = 9i32,
        FullBody_LeftArmUpper = 10i32,
        FullBody_LeftArmLower = 11i32,
        FullBody_LeftHandWristTwist = 12i32,
        FullBody_RightShoulder = 13i32,
        FullBody_RightScapula = 14i32,
        FullBody_RightArmUpper = 15i32,
        FullBody_RightArmLower = 16i32,
        FullBody_RightHandWristTwist = 17i32,
        FullBody_LeftHandPalm = 18i32,
        FullBody_LeftHandWrist = 19i32,
        FullBody_LeftHandThumbMetacarpal = 20i32,
        FullBody_LeftHandThumbProximal = 21i32,
        FullBody_LeftHandThumbDistal = 22i32,
        FullBody_LeftHandThumbTip = 23i32,
        FullBody_LeftHandIndexMetacarpal = 24i32,
        FullBody_LeftHandIndexProximal = 25i32,
        FullBody_LeftHandIndexIntermediate = 26i32,
        FullBody_LeftHandIndexDistal = 27i32,
        FullBody_LeftHandIndexTip = 28i32,
        FullBody_LeftHandMiddleMetacarpal = 29i32,
        FullBody_LeftHandMiddleProximal = 30i32,
        FullBody_LeftHandMiddleIntermediate = 31i32,
        FullBody_LeftHandMiddleDistal = 32i32,
        FullBody_LeftHandMiddleTip = 33i32,
        FullBody_LeftHandRingMetacarpal = 34i32,
        FullBody_LeftHandRingProximal = 35i32,
        FullBody_LeftHandRingIntermediate = 36i32,
        FullBody_LeftHandRingDistal = 37i32,
        FullBody_LeftHandRingTip = 38i32,
        FullBody_LeftHandLittleMetacarpal = 39i32,
        FullBody_LeftHandLittleProximal = 40i32,
        FullBody_LeftHandLittleIntermediate = 41i32,
        FullBody_LeftHandLittleDistal = 42i32,
        FullBody_LeftHandLittleTip = 43i32,
        FullBody_RightHandPalm = 44i32,
        FullBody_RightHandWrist = 45i32,
        FullBody_RightHandThumbMetacarpal = 46i32,
        FullBody_RightHandThumbProximal = 47i32,
        FullBody_RightHandThumbDistal = 48i32,
        FullBody_RightHandThumbTip = 49i32,
        FullBody_RightHandIndexMetacarpal = 50i32,
        FullBody_RightHandIndexProximal = 51i32,
        FullBody_RightHandIndexIntermediate = 52i32,
        FullBody_RightHandIndexDistal = 53i32,
        FullBody_RightHandIndexTip = 54i32,
        FullBody_RightHandMiddleMetacarpal = 55i32,
        FullBody_RightHandMiddleProximal = 56i32,
        FullBody_RightHandMiddleIntermediate = 57i32,
        FullBody_RightHandMiddleDistal = 58i32,
        FullBody_RightHandMiddleTip = 59i32,
        FullBody_RightHandRingMetacarpal = 60i32,
        FullBody_RightHandRingProximal = 61i32,
        FullBody_RightHandRingIntermediate = 62i32,
        FullBody_RightHandRingDistal = 63i32,
        FullBody_RightHandRingTip = 64i32,
        FullBody_RightHandLittleMetacarpal = 65i32,
        FullBody_RightHandLittleProximal = 66i32,
        FullBody_RightHandLittleIntermediate = 67i32,
        FullBody_RightHandLittleDistal = 68i32,
        FullBody_RightHandLittleTip = 69i32,
        FullBody_LeftUpperLeg = 70i32,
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
        NoOverride = 85i32,
        Remove = 86i32,
        ;
        FullBody_Start = FullBody_Root,
    }
}
#[cfg(feature = "cordl_class_OVRUnityHumanoidSkeletonRetargeter+OVRSkeletonMetadata")]
cordl_type! {
    #[il2cpp("", "OVRUnityHumanoidSkeletonRetargeter/OVRSkeletonMetadata", feature = "OVRUnityHumanoidSkeletonRetargeter+OVRSkeletonMetadata")]
    class OVRUnityHumanoidSkeletonRetargeter_OVRSkeletonMetadata: __il::Il2CppObject {
        fields {
            pub _BodyToBoneData_k__BackingField: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::UnityEngine::HumanBodyBones, __il::Gc<crate::GlobalNamespace::OVRUnityHumanoidSkeletonRetargeter_OVRSkeletonMetadata_BoneData>>>,
            pub _boneEnumValues: __il::Gc<__il::Il2CppArray<crate::UnityEngine::HumanBodyBones>>,
        }
        types {
            #[cfg(feature = "OVRUnityHumanoidSkeletonRetargeter+OVRSkeletonMetadata+BoneData")]
            pub BoneData = crate::GlobalNamespace::OVRUnityHumanoidSkeletonRetargeter_OVRSkeletonMetadata_BoneData;
        }
        methods {
            inst fn AssembleSkeleton(skeleton: __il::Gc<crate::GlobalNamespace::OVRSkeleton>, useBindPose: bool, customBoneIdToHumanBodyBone: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::GlobalNamespace::OVRSkeleton_BoneId, crate::UnityEngine::HumanBodyBones>>, bodyBonesMappingInterface: __il::Gc<crate::GlobalNamespace::OVRHumanBodyBonesMappingsInterface>, useFullBody: bool);
            inst fn BuildBoneData(animator: __il::Gc<crate::UnityEngine::Animator>, bodyBonesMappingInterface: __il::Gc<crate::GlobalNamespace::OVRHumanBodyBonesMappingsInterface>);
            inst fn BuildBoneDataSkeleton(skeleton: __il::Gc<crate::GlobalNamespace::OVRSkeleton>, useBindPose: bool, customBoneIdToHumanBodyBone: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::GlobalNamespace::OVRSkeleton_BoneId, crate::UnityEngine::HumanBodyBones>>, bodyBonesMappingInterface: __il::Gc<crate::GlobalNamespace::OVRHumanBodyBonesMappingsInterface>);
            inst fn BuildBoneDataSkeletonFullBody(skeleton: __il::Gc<crate::GlobalNamespace::OVRSkeleton>, useBindPose: bool, customBoneIdToHumanBodyBone: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::GlobalNamespace::OVRSkeleton_BoneId, crate::UnityEngine::HumanBodyBones>>, bodyBonesMappingInterface: __il::Gc<crate::GlobalNamespace::OVRHumanBodyBonesMappingsInterface>);
            inst fn BuildCoordinateAxesForAllBones();
            static fn CreateQuaternionForBoneData(fromPosition: crate::UnityEngine::Vector3, toPosition: crate::UnityEngine::Vector3) -> crate::UnityEngine::Quaternion;
            static fn CreateQuaternionForBoneDataWithRightVec(fromPosition: crate::UnityEngine::Vector3, toPosition: crate::UnityEngine::Vector3, rightVector: crate::UnityEngine::Vector3) -> crate::UnityEngine::Quaternion;
            static fn FindBoneWithBoneId(bones: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::GlobalNamespace::OVRBone>>>, boneId: crate::GlobalNamespace::OVRSkeleton_BoneId) -> __il::Gc<crate::GlobalNamespace::OVRBone>;
            static fn FindFirstChild(startTransform: __il::Gc<crate::UnityEngine::Transform>, currTransform: __il::Gc<crate::UnityEngine::Transform>) -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn FixJointPairEndPositionHand(jointPairEndPosition: crate::UnityEngine::Vector3, humanBodyBone: crate::UnityEngine::HumanBodyBones) -> crate::UnityEngine::Vector3;
            ctor fn New_Animator_OVRHumanBodyBonesMappingsInterface1(animator: __il::Gc<crate::UnityEngine::Animator>, bodyBonesMappingInterface: __il::Gc<crate::GlobalNamespace::OVRHumanBodyBonesMappingsInterface>);
            ctor fn New_OVRSkeleton__cordl_bool_Dictionary_2_OVRHumanBodyBonesMappingsInterface2(skeleton: __il::Gc<crate::GlobalNamespace::OVRSkeleton>, useBindPose: bool, customBoneIdToHumanBodyBone: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::GlobalNamespace::OVRSkeleton_BoneId, crate::UnityEngine::HumanBodyBones>>, bodyBonesMappingInterface: __il::Gc<crate::GlobalNamespace::OVRHumanBodyBonesMappingsInterface>);
            ctor fn New_OVRSkeleton__cordl_bool_Dictionary_2__cordl_bool_OVRHumanBodyBonesMappingsInterface3(skeleton: __il::Gc<crate::GlobalNamespace::OVRSkeleton>, useBindPose: bool, customBoneIdToHumanBodyBone: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::GlobalNamespace::OVRSkeleton_BoneId, crate::UnityEngine::HumanBodyBones>>, useFullBody: bool, bodyBonesMappingInterface: __il::Gc<crate::GlobalNamespace::OVRHumanBodyBonesMappingsInterface>);
            ctor fn New_OVRUnityHumanoidSkeletonRetargeter_OVRSkeletonMetadata0(otherSkeletonMetaData: __il::Gc<crate::GlobalNamespace::OVRUnityHumanoidSkeletonRetargeter_OVRSkeletonMetadata>);
            inst fn _ctor_Animator_OVRHumanBodyBonesMappingsInterface1(animator: __il::Gc<crate::UnityEngine::Animator>, bodyBonesMappingInterface: __il::Gc<crate::GlobalNamespace::OVRHumanBodyBonesMappingsInterface>) = ".ctor";
            inst fn _ctor_OVRSkeleton__cordl_bool_Dictionary_2_OVRHumanBodyBonesMappingsInterface2(skeleton: __il::Gc<crate::GlobalNamespace::OVRSkeleton>, useBindPose: bool, customBoneIdToHumanBodyBone: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::GlobalNamespace::OVRSkeleton_BoneId, crate::UnityEngine::HumanBodyBones>>, bodyBonesMappingInterface: __il::Gc<crate::GlobalNamespace::OVRHumanBodyBonesMappingsInterface>) = ".ctor";
            inst fn _ctor_OVRSkeleton__cordl_bool_Dictionary_2__cordl_bool_OVRHumanBodyBonesMappingsInterface3(skeleton: __il::Gc<crate::GlobalNamespace::OVRSkeleton>, useBindPose: bool, customBoneIdToHumanBodyBone: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::GlobalNamespace::OVRSkeleton_BoneId, crate::UnityEngine::HumanBodyBones>>, useFullBody: bool, bodyBonesMappingInterface: __il::Gc<crate::GlobalNamespace::OVRHumanBodyBonesMappingsInterface>) = ".ctor";
            inst fn _ctor_OVRUnityHumanoidSkeletonRetargeter_OVRSkeletonMetadata0(otherSkeletonMetaData: __il::Gc<crate::GlobalNamespace::OVRUnityHumanoidSkeletonRetargeter_OVRSkeletonMetadata>) = ".ctor";
            inst fn get_BodyToBoneData() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::UnityEngine::HumanBodyBones, __il::Gc<crate::GlobalNamespace::OVRUnityHumanoidSkeletonRetargeter_OVRSkeletonMetadata_BoneData>>>;
        }
    }
}
#[cfg(feature = "cordl_class_OVRUnityHumanoidSkeletonRetargeter+OVRSkeletonMetadata+BoneData")]
cordl_type! {
    #[il2cpp("", "OVRUnityHumanoidSkeletonRetargeter/OVRSkeletonMetadata/BoneData", feature = "OVRUnityHumanoidSkeletonRetargeter+OVRSkeletonMetadata+BoneData")]
    class OVRUnityHumanoidSkeletonRetargeter_OVRSkeletonMetadata_BoneData: __il::Il2CppObject {
        fields {
            pub OriginalJoint: __il::Gc<crate::UnityEngine::Transform>,
            pub FromPosition: crate::UnityEngine::Vector3,
            pub ToPosition: crate::UnityEngine::Vector3,
            pub JointPairStart: __il::Gc<crate::UnityEngine::Transform>,
            pub JointPairEnd: __il::Gc<crate::UnityEngine::Transform>,
            pub JointPairOrientation: crate::UnityEngine::Quaternion,
            pub CorrectionQuaternion: crate::System::Nullable_1<crate::UnityEngine::Quaternion>,
            pub ParentTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub DegenerateJoint: bool,
        }
        methods {
            ctor fn New_0();
            ctor fn New_OVRUnityHumanoidSkeletonRetargeter_OVRSkeletonMetadata_BoneData1(otherBoneData: __il::Gc<crate::GlobalNamespace::OVRUnityHumanoidSkeletonRetargeter_OVRSkeletonMetadata_BoneData>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_OVRUnityHumanoidSkeletonRetargeter_OVRSkeletonMetadata_BoneData1(otherBoneData: __il::Gc<crate::GlobalNamespace::OVRUnityHumanoidSkeletonRetargeter_OVRSkeletonMetadata_BoneData>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRUnityHumanoidSkeletonRetargeter+UpdateType")]
cordl_type! {
    #[il2cpp("", "OVRUnityHumanoidSkeletonRetargeter/UpdateType")]
    enum OVRUnityHumanoidSkeletonRetargeter_UpdateType: i32 {
        FixedUpdateOnly = 0i32,
        UpdateOnly = 1i32,
        FixedUpdateAndUpdate = 2i32,
    }
}
