use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GameplayModifierMaskExtensions")]
cordl_type! {
    #[il2cpp("", "GameplayModifierMaskExtensions", feature = "GameplayModifierMaskExtensions")]
    class GameplayModifierMaskExtensions: __il::Il2CppObject {
        methods {
            static fn Contains(mask: crate::GlobalNamespace::GameplayModifierMask, other: crate::GlobalNamespace::GameplayModifierMask) -> bool;
            static fn DifferenceFrom(mask: crate::GlobalNamespace::GameplayModifierMask, other: crate::GlobalNamespace::GameplayModifierMask) -> i32;
            static fn ToGameplayModifierMask(gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>) -> crate::GlobalNamespace::GameplayModifierMask;
            static fn ToHexString(mask: crate::GlobalNamespace::GameplayModifierMask) -> __il::Gc<__il::Il2CppString>;
            static fn ToMask(gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>) -> crate::GlobalNamespace::GameplayModifierMask;
            static fn ToModifiers(gameplayModifierMask: crate::GlobalNamespace::GameplayModifierMask) -> __il::Gc<crate::GlobalNamespace::GameplayModifiers>;
        }
    }
}
