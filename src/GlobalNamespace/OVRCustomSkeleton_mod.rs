use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRCustomSkeleton")]
cordl_type! {
    #[il2cpp("", "OVRCustomSkeleton", feature = "OVRCustomSkeleton")]
    class OVRCustomSkeleton: crate::GlobalNamespace::OVRSkeleton, marker = UnityObject {
        implements {
            crate::UnityEngine::ISerializationCallbackReceiver,
        }
        fields {
            pub _customBones_V2: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Transform>>>,
            pub retargetingType: crate::GlobalNamespace::OVRCustomSkeleton_RetargetingType,
        }
        types {
            #[cfg(feature = "OVRCustomSkeleton+RetargetingType")]
            pub RetargetingType = crate::GlobalNamespace::OVRCustomSkeleton_RetargetingType;
        }
        methods {
            inst fn AllocateBones();
            virtual(7) fn GetBoneTransform(boneId: crate::GlobalNamespace::OVRSkeleton_BoneId) -> __il::Gc<crate::UnityEngine::Transform>;
            ctor fn New();
            virtual(4) fn SetSkeletonType(skeletonType: crate::GlobalNamespace::OVRSkeleton_SkeletonType);
            inst fn UnityEngine_ISerializationCallbackReceiver_OnAfterDeserialize() = "UnityEngine.ISerializationCallbackReceiver.OnAfterDeserialize";
            inst fn UnityEngine_ISerializationCallbackReceiver_OnBeforeSerialize() = "UnityEngine.ISerializationCallbackReceiver.OnBeforeSerialize";
            inst fn _ctor() = ".ctor";
            inst fn get_CustomBones() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Transform>>>;
        }
    }
}
#[cfg(feature = "cordl_class_OVRCustomSkeleton+RetargetingType")]
cordl_type! {
    #[il2cpp("", "OVRCustomSkeleton/RetargetingType")]
    enum OVRCustomSkeleton_RetargetingType: i32 {
        OculusSkeleton = 0i32,
    }
}
