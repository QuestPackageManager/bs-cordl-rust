use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+SoftJointLimit")]
cordl_type! {
    #[il2cpp("UnityEngine", "SoftJointLimit", feature = "UnityEngine+SoftJointLimit")]
    struct SoftJointLimit {
        fields {
            pub m_Limit: f32,
            pub m_Bounciness: f32,
            pub m_ContactDistance: f32,
        }
        methods {
            inst fn get_bounciness() -> f32;
            inst fn get_contactDistance() -> f32;
            inst fn get_limit() -> f32;
            inst fn set_bounciness(value: f32);
            inst fn set_contactDistance(value: f32);
            inst fn set_limit(value: f32);
        }
    }
}
