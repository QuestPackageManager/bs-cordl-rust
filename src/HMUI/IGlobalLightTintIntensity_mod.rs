use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+IGlobalLightTintIntensity")]
cordl_type! {
    #[il2cpp("HMUI", "IGlobalLightTintIntensity", feature = "HMUI+IGlobalLightTintIntensity")]
    interface IGlobalLightTintIntensity, contract = IGlobalLightTintIntensity_Methods {
        methods {
            virtual(0) fn get_globalLightTintIntensity() -> f32;
            virtual(1) fn set_globalLightTintIntensity(value: f32);
        }
    }
}
