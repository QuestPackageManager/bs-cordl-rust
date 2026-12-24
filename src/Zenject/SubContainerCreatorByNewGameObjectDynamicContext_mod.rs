use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+SubContainerCreatorByNewGameObjectDynamicContext")]
cordl_type! {
    #[il2cpp("Zenject", "SubContainerCreatorByNewGameObjectDynamicContext", feature = "Zenject+SubContainerCreatorByNewGameObjectDynamicContext")]
    class SubContainerCreatorByNewGameObjectDynamicContext: crate::Zenject::SubContainerCreatorDynamicContext, contract = SubContainerCreatorByNewGameObjectDynamicContext_Methods {
        fields {
            pub _gameObjectBindInfo: __il::Gc<crate::Zenject::GameObjectCreationParameters>,
        }
        methods {
            virtual(6) fn CreateGameObject(shouldMakeActive: __il::ByRefMut<bool>) -> __il::Gc<crate::UnityEngine::GameObject>;
            ctor fn New(container: __il::Gc<crate::Zenject::DiContainer>, gameObjectBindInfo: __il::Gc<crate::Zenject::GameObjectCreationParameters>);
            inst fn _ctor(container: __il::Gc<crate::Zenject::DiContainer>, gameObjectBindInfo: __il::Gc<crate::Zenject::GameObjectCreationParameters>) = ".ctor";
        }
    }
}
