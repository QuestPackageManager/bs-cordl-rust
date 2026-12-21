use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+SubContainerCreatorByNewPrefabWithParams")]
cordl_type! {
    #[il2cpp("Zenject", "SubContainerCreatorByNewPrefabWithParams", feature = "Zenject+SubContainerCreatorByNewPrefabWithParams")]
    class SubContainerCreatorByNewPrefabWithParams: __il::Il2CppObject {
        implements {
            crate::Zenject::ISubContainerCreator,
        }
        fields {
            pub _container: __il::Gc<crate::Zenject::DiContainer>,
            pub _prefabProvider: __il::Gc<crate::Zenject::IPrefabProvider>,
            pub _installerType: __il::Gc<crate::System::Type>,
            pub _gameObjectBindInfo: __il::Gc<crate::Zenject::GameObjectCreationParameters>,
        }
        methods {
            inst fn CreateSubContainer(args: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>, parentContext: __il::Gc<crate::Zenject::InjectContext>) -> __il::Gc<crate::Zenject::DiContainer>;
            inst fn CreateTempContainer(args: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>) -> __il::Gc<crate::Zenject::DiContainer>;
            ctor fn New(installerType: __il::Gc<crate::System::Type>, container: __il::Gc<crate::Zenject::DiContainer>, prefabProvider: __il::Gc<crate::Zenject::IPrefabProvider>, gameObjectBindInfo: __il::Gc<crate::Zenject::GameObjectCreationParameters>);
            inst fn _ctor(installerType: __il::Gc<crate::System::Type>, container: __il::Gc<crate::Zenject::DiContainer>, prefabProvider: __il::Gc<crate::Zenject::IPrefabProvider>, gameObjectBindInfo: __il::Gc<crate::Zenject::GameObjectCreationParameters>) = ".ctor";
            inst fn get_Container() -> __il::Gc<crate::Zenject::DiContainer>;
        }
    }
}
