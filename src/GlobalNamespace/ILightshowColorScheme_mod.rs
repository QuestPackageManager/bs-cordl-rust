use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ILightshowColorScheme")]
cordl_type! {
    #[il2cpp("", "ILightshowColorScheme", feature = "ILightshowColorScheme")]
    interface ILightshowColorScheme, contract = ILightshowColorScheme_Methods {
        methods {
            virtual(1) fn get_environmentColor0() -> crate::UnityEngine::Color;
            virtual(3) fn get_environmentColor0Boost() -> crate::UnityEngine::Color;
            virtual(2) fn get_environmentColor1() -> crate::UnityEngine::Color;
            virtual(4) fn get_environmentColor1Boost() -> crate::UnityEngine::Color;
            virtual(0) fn get_overrideLights() -> bool;
            virtual(5) fn get_supportsEnvironmentColorBoost() -> bool;
        }
    }
}
