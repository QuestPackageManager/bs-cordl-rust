use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IGameplayColorScheme")]
cordl_type! {
    #[il2cpp("", "IGameplayColorScheme", feature = "IGameplayColorScheme")]
    interface IGameplayColorScheme, contract = IGameplayColorScheme_Methods {
        methods {
            virtual(3) fn get_obstaclesColor() -> crate::UnityEngine::Color;
            virtual(0) fn get_overrideNotes() -> bool;
            virtual(1) fn get_saberAColor() -> crate::UnityEngine::Color;
            virtual(2) fn get_saberBColor() -> crate::UnityEngine::Color;
        }
    }
}
