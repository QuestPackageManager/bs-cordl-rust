use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GameplayTypeExtensions")]
cordl_type! {
    #[il2cpp("", "GameplayTypeExtensions", feature = "GameplayTypeExtensions")]
    class GameplayTypeExtensions: __il::Il2CppObject {
        methods {
            static fn CompoundIdPartName(gameplayType: crate::GlobalNamespace::GameplayType) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
