use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+PrefabProvider")]
cordl_type! {
    #[il2cpp("Zenject", "PrefabProvider", feature = "Zenject+PrefabProvider")]
    class PrefabProvider: __il::Il2CppObject {
        implements {
            crate::Zenject::IPrefabProvider,
        }
        fields {
            pub _prefab: __il::Gc<crate::UnityEngine::Object>,
        }
        methods {
            inst fn GetPrefab() -> __il::Gc<crate::UnityEngine::Object>;
            ctor fn New(prefab: __il::Gc<crate::UnityEngine::Object>);
            inst fn _ctor(prefab: __il::Gc<crate::UnityEngine::Object>) = ".ctor";
        }
    }
}
