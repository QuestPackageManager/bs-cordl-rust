use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRHumanBodyBonesMappingsInterface")]
cordl_type! {
    #[il2cpp("", "OVRHumanBodyBonesMappingsInterface", feature = "OVRHumanBodyBonesMappingsInterface")]
    interface OVRHumanBodyBonesMappingsInterface, contract = OVRHumanBodyBonesMappingsInterface_Methods {
        methods {
            virtual(3) fn get_GetBoneIdToHumanBodyBone() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::GlobalNamespace::OVRSkeleton_BoneId, crate::UnityEngine::HumanBodyBones>>;
            virtual(5) fn get_GetBoneIdToJointPair() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::GlobalNamespace::OVRSkeleton_BoneId, __il::Gc<crate::System::Tuple_2<crate::GlobalNamespace::OVRSkeleton_BoneId, crate::GlobalNamespace::OVRSkeleton_BoneId>>>>;
            virtual(1) fn get_GetBoneToBodySection() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::UnityEngine::HumanBodyBones, crate::GlobalNamespace::OVRUnityHumanoidSkeletonRetargeter_OVRHumanBodyBonesMappings_BodySection>>;
            virtual(0) fn get_GetBoneToJointPair() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::UnityEngine::HumanBodyBones, __il::Gc<crate::System::Tuple_2<crate::UnityEngine::HumanBodyBones, crate::UnityEngine::HumanBodyBones>>>>;
            virtual(2) fn get_GetFullBodyBoneIdToHumanBodyBone() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::GlobalNamespace::OVRSkeleton_BoneId, crate::UnityEngine::HumanBodyBones>>;
            virtual(4) fn get_GetFullBodyBoneIdToJointPair() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::GlobalNamespace::OVRSkeleton_BoneId, __il::Gc<crate::System::Tuple_2<crate::GlobalNamespace::OVRSkeleton_BoneId, crate::GlobalNamespace::OVRSkeleton_BoneId>>>>;
        }
    }
}
