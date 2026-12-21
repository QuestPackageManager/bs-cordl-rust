use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+SoftJointLimitSpring")]
cordl_type! {
    #[il2cpp("UnityEngine", "SoftJointLimitSpring", feature = "UnityEngine+SoftJointLimitSpring")]
    struct SoftJointLimitSpring {
        fields {
            pub m_Spring: f32,
            pub m_Damper: f32,
        }
        methods {
            inst fn get_damper() -> f32;
            inst fn get_spring() -> f32;
            inst fn set_damper(value: f32);
            inst fn set_spring(value: f32);
        }
    }
}
