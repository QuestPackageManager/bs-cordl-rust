use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ModifiableContactPatch")]
cordl_type! {
    #[il2cpp("UnityEngine", "ModifiableContactPatch", feature = "UnityEngine+ModifiableContactPatch")]
    struct ModifiableContactPatch {
        fields {
            pub massProperties: crate::UnityEngine::ModifiableMassProperties,
            pub normal: crate::UnityEngine::Vector3,
            pub restitution: f32,
            pub dynamicFriction: f32,
            pub staticFriction: f32,
            pub startContactIndex: u8,
            pub contactCount: u8,
            pub materialFlags: u8,
            pub internalFlags: u8,
            pub materialIndex: u16,
            pub otherMaterialIndex: u16,
        }
        types {
            #[cfg(feature = "UnityEngine+ModifiableContactPatch+Flags")]
            pub Flags = crate::UnityEngine::ModifiableContactPatch_Flags;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ModifiableContactPatch+Flags")]
cordl_type! {
    #[il2cpp("UnityEngine", "ModifiableContactPatch/Flags")]
    enum ModifiableContactPatch_Flags: i32 {
        HasFaceIndices = 1i32,
        HasMaxImpulse = 32i32,
        HasModifiedMassRatios = 8i32,
        HasTargetVelocity = 16i32,
        RegeneratePatches = 64i32,
    }
}
