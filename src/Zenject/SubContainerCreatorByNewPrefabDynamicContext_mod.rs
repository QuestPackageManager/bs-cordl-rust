use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+SubContainerCreatorByNewPrefabDynamicContext")]
cordl_type! {
    #[il2cpp("Zenject", "SubContainerCreatorByNewPrefabDynamicContext", feature = "Zenject+SubContainerCreatorByNewPrefabDynamicContext")]
    class SubContainerCreatorByNewPrefabDynamicContext: crate::Zenject::SubContainerCreatorDynamicContext, contract = SubContainerCreatorByNewPrefabDynamicContext_Methods {
        fields {
            pub _prefabProvider: __il::Gc<crate::Zenject::IPrefabProvider>,
            pub _gameObjectBindInfo: __il::Gc<crate::Zenject::GameObjectCreationParameters>,
        }
        methods {
            virtual(6) fn CreateGameObject(shouldMakeActive: __il::ByRefMut<bool>) -> __il::Gc<crate::UnityEngine::GameObject>;
            ctor fn New(container: __il::Gc<crate::Zenject::DiContainer>, prefabProvider: __il::Gc<crate::Zenject::IPrefabProvider>, gameObjectBindInfo: __il::Gc<crate::Zenject::GameObjectCreationParameters>);
            inst fn _ctor(container: __il::Gc<crate::Zenject::DiContainer>, prefabProvider: __il::Gc<crate::Zenject::IPrefabProvider>, gameObjectBindInfo: __il::Gc<crate::Zenject::GameObjectCreationParameters>) = ".ctor";
        }
    }
}
