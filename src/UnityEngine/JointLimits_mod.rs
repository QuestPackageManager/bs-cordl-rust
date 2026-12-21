use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+JointLimits")]
cordl_type! {
    #[il2cpp("UnityEngine", "JointLimits", feature = "UnityEngine+JointLimits")]
    struct JointLimits {
        fields {
            pub m_Min: f32,
            pub m_Max: f32,
            pub m_Bounciness: f32,
            pub m_BounceMinVelocity: f32,
            pub m_ContactDistance: f32,
            pub minBounce: f32,
            pub maxBounce: f32,
        }
        methods {
            inst fn get_bounceMinVelocity() -> f32;
            inst fn get_bounciness() -> f32;
            inst fn get_contactDistance() -> f32;
            inst fn get_max() -> f32;
            inst fn get_min() -> f32;
            inst fn set_bounceMinVelocity(value: f32);
            inst fn set_bounciness(value: f32);
            inst fn set_contactDistance(value: f32);
            inst fn set_max(value: f32);
            inst fn set_min(value: f32);
        }
    }
}
