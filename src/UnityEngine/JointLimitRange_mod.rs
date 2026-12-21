use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+JointLimitRange")]
cordl_type! {
    #[il2cpp("UnityEngine", "JointLimitRange", feature = "UnityEngine+JointLimitRange")]
    struct JointLimitRange {
        fields {
            pub min: f32,
            pub max: f32,
        }
    }
}
