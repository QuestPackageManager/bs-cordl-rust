use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+IPrefabProvider")]
cordl_type! {
    #[il2cpp("Zenject", "IPrefabProvider", feature = "Zenject+IPrefabProvider")]
    interface IPrefabProvider, contract = IPrefabProvider_Methods {
        methods {
            virtual(0) fn GetPrefab() -> __il::Gc<crate::UnityEngine::Object>;
        }
    }
}
