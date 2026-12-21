use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ModifiableMassProperties")]
cordl_type! {
    #[il2cpp("UnityEngine", "ModifiableMassProperties", feature = "UnityEngine+ModifiableMassProperties")]
    struct ModifiableMassProperties {
        fields {
            pub inverseMassScale: f32,
            pub inverseInertiaScale: f32,
            pub otherInverseMassScale: f32,
            pub otherInverseInertiaScale: f32,
        }
    }
}
