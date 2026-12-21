use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Experimental+GlobalIllumination+LinearColor")]
cordl_type! {
    #[il2cpp("UnityEngine.Experimental.GlobalIllumination", "LinearColor", feature = "UnityEngine+Experimental+GlobalIllumination+LinearColor")]
    struct LinearColor {
        fields {
            pub m_red: f32,
            pub m_green: f32,
            pub m_blue: f32,
            pub m_intensity: f32,
        }
        methods {
            static fn Black() -> crate::UnityEngine::Experimental::GlobalIllumination::LinearColor;
            static fn Convert(color: crate::UnityEngine::Color, intensity: f32) -> crate::UnityEngine::Experimental::GlobalIllumination::LinearColor;
            inst fn get_blue() -> f32;
            inst fn get_green() -> f32;
            inst fn get_red() -> f32;
            inst fn set_blue(value: f32);
            inst fn set_green(value: f32);
            inst fn set_red(value: f32);
        }
    }
}
