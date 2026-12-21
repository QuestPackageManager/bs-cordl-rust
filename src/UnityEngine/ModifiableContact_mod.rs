use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ModifiableContact")]
cordl_type! {
    #[il2cpp("UnityEngine", "ModifiableContact", feature = "UnityEngine+ModifiableContact")]
    struct ModifiableContact {
        fields {
            pub contact: crate::UnityEngine::Vector3,
            pub separation: f32,
            pub targetVelocity: crate::UnityEngine::Vector3,
            pub maxImpulse: f32,
            pub normal: crate::UnityEngine::Vector3,
            pub restitution: f32,
            pub materialFlags: u32,
            pub materialIndex: u16,
            pub otherMaterialIndex: u16,
            pub staticFriction: f32,
            pub dynamicFriction: f32,
        }
    }
}
