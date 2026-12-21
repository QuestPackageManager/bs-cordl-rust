use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRBone")]
cordl_type! {
    #[il2cpp("", "OVRBone", feature = "OVRBone")]
    class OVRBone: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _Id_k__BackingField: crate::GlobalNamespace::OVRSkeleton_BoneId,
            pub _ParentBoneIndex_k__BackingField: i16,
            pub _Transform_k__BackingField: __il::Gc<crate::UnityEngine::Transform>,
        }
        methods {
            inst fn Dispose();
            ctor fn New_0();
            ctor fn New_OVRSkeleton_BoneId_i16_Transform1(id: crate::GlobalNamespace::OVRSkeleton_BoneId, parentBoneIndex: i16, trans: __il::Gc<crate::UnityEngine::Transform>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_OVRSkeleton_BoneId_i16_Transform1(id: crate::GlobalNamespace::OVRSkeleton_BoneId, parentBoneIndex: i16, trans: __il::Gc<crate::UnityEngine::Transform>) = ".ctor";
            inst fn get_Id() -> crate::GlobalNamespace::OVRSkeleton_BoneId;
            inst fn get_ParentBoneIndex() -> i16;
            inst fn get_Transform() -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn set_Id(value: crate::GlobalNamespace::OVRSkeleton_BoneId);
            inst fn set_ParentBoneIndex(value: i16);
            inst fn set_Transform(value: __il::Gc<crate::UnityEngine::Transform>);
        }
    }
}
