use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+AsyncInitialization+AddressablesLoader")]
cordl_type! {
    #[il2cpp("BGLib.AsyncInitialization", "AddressablesLoader", feature = "BGLib+AsyncInitialization+AddressablesLoader")]
    class AddressablesLoader: __il::Il2CppObject {
        methods {
            static fn InstantiateFromAddressableToContainer<TInstantiate, TReturn>(prefab: __il::Gc<crate::UnityEngine::AddressableAssets::AssetReferenceGameObject>, container: __il::Gc<crate::Zenject::DiContainer>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<TReturn>>;
        }
    }
}
