use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+SubContainerCreatorByNewPrefab")]
cordl_type! {
    #[il2cpp("Zenject", "SubContainerCreatorByNewPrefab", feature = "Zenject+SubContainerCreatorByNewPrefab")]
    class SubContainerCreatorByNewPrefab: __il::Il2CppObject {
        implements {
            crate::Zenject::ISubContainerCreator,
        }
        fields {
            pub _gameObjectBindInfo: __il::Gc<crate::Zenject::GameObjectCreationParameters>,
            pub _prefabProvider: __il::Gc<crate::Zenject::IPrefabProvider>,
            pub _container: __il::Gc<crate::Zenject::DiContainer>,
        }
        methods {
            inst fn CreateSubContainer(args: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>, parentContext: __il::Gc<crate::Zenject::InjectContext>) -> __il::Gc<crate::Zenject::DiContainer>;
            ctor fn New(container: __il::Gc<crate::Zenject::DiContainer>, prefabProvider: __il::Gc<crate::Zenject::IPrefabProvider>, gameObjectBindInfo: __il::Gc<crate::Zenject::GameObjectCreationParameters>);
            inst fn _ctor(container: __il::Gc<crate::Zenject::DiContainer>, prefabProvider: __il::Gc<crate::Zenject::IPrefabProvider>, gameObjectBindInfo: __il::Gc<crate::Zenject::GameObjectCreationParameters>) = ".ctor";
        }
    }
}
