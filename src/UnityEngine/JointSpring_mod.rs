use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+JointSpring")]
cordl_type! {
    #[il2cpp("UnityEngine", "JointSpring", feature = "UnityEngine+JointSpring")]
    struct JointSpring {
        fields {
            pub spring: f32,
            pub damper: f32,
            pub targetPosition: f32,
        }
    }
}
