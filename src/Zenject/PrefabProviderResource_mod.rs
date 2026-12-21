use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+PrefabProviderResource")]
cordl_type! {
    #[il2cpp("Zenject", "PrefabProviderResource", feature = "Zenject+PrefabProviderResource")]
    class PrefabProviderResource: __il::Il2CppObject {
        implements {
            crate::Zenject::IPrefabProvider,
        }
        fields {
            pub _resourcePath: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn GetPrefab() -> __il::Gc<crate::UnityEngine::Object>;
            ctor fn New(resourcePath: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(resourcePath: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
