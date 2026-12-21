use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRBoneCapsule")]
cordl_type! {
    #[il2cpp("", "OVRBoneCapsule", feature = "OVRBoneCapsule")]
    class OVRBoneCapsule: __il::Il2CppObject {
        fields {
            pub _BoneIndex_k__BackingField: i16,
            pub _CapsuleRigidbody_k__BackingField: __il::Gc<crate::UnityEngine::Rigidbody>,
            pub _CapsuleCollider_k__BackingField: __il::Gc<crate::UnityEngine::CapsuleCollider>,
        }
        methods {
            inst fn Cleanup();
            ctor fn New_0();
            ctor fn New_i16_Rigidbody_CapsuleCollider1(boneIndex: i16, capsuleRigidBody: __il::Gc<crate::UnityEngine::Rigidbody>, capsuleCollider: __il::Gc<crate::UnityEngine::CapsuleCollider>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_i16_Rigidbody_CapsuleCollider1(boneIndex: i16, capsuleRigidBody: __il::Gc<crate::UnityEngine::Rigidbody>, capsuleCollider: __il::Gc<crate::UnityEngine::CapsuleCollider>) = ".ctor";
            inst fn get_BoneIndex() -> i16;
            inst fn get_CapsuleCollider() -> __il::Gc<crate::UnityEngine::CapsuleCollider>;
            inst fn get_CapsuleRigidbody() -> __il::Gc<crate::UnityEngine::Rigidbody>;
            inst fn set_BoneIndex(value: i16);
            inst fn set_CapsuleCollider(value: __il::Gc<crate::UnityEngine::CapsuleCollider>);
            inst fn set_CapsuleRigidbody(value: __il::Gc<crate::UnityEngine::Rigidbody>);
        }
    }
}
