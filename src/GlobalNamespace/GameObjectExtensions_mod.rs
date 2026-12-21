use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GameObjectExtensions")]
cordl_type! {
    #[il2cpp("", "GameObjectExtensions", feature = "GameObjectExtensions")]
    class GameObjectExtensions: __il::Il2CppObject {
        methods {
            static fn ActivateSafe(gameObject: __il::Gc<crate::UnityEngine::GameObject>);
            static fn DeactivateSafe(gameObject: __il::Gc<crate::UnityEngine::GameObject>);
        }
    }
}
