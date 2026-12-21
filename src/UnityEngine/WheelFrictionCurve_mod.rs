use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+WheelFrictionCurve")]
cordl_type! {
    #[il2cpp("UnityEngine", "WheelFrictionCurve", feature = "UnityEngine+WheelFrictionCurve")]
    struct WheelFrictionCurve {
        fields {
            pub m_ExtremumSlip: f32,
            pub m_ExtremumValue: f32,
            pub m_AsymptoteSlip: f32,
            pub m_AsymptoteValue: f32,
            pub m_Stiffness: f32,
        }
        methods {
            inst fn get_asymptoteSlip() -> f32;
            inst fn get_asymptoteValue() -> f32;
            inst fn get_extremumSlip() -> f32;
            inst fn get_extremumValue() -> f32;
            inst fn get_stiffness() -> f32;
            inst fn set_asymptoteSlip(value: f32);
            inst fn set_asymptoteValue(value: f32);
            inst fn set_extremumSlip(value: f32);
            inst fn set_extremumValue(value: f32);
            inst fn set_stiffness(value: f32);
        }
    }
}
