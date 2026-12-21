use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+SubContainerCreatorByNewPrefabInstaller")]
cordl_type! {
    #[il2cpp("Zenject", "SubContainerCreatorByNewPrefabInstaller", feature = "Zenject+SubContainerCreatorByNewPrefabInstaller")]
    class SubContainerCreatorByNewPrefabInstaller: crate::Zenject::SubContainerCreatorByNewPrefabDynamicContext {
        fields {
            pub _installerType: __il::Gc<crate::System::Type>,
            pub _extraArgs: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>,
        }
        methods {
            virtual(5) fn AddInstallers(args: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>, context: __il::Gc<crate::Zenject::GameObjectContext>);
            ctor fn New(container: __il::Gc<crate::Zenject::DiContainer>, prefabProvider: __il::Gc<crate::Zenject::IPrefabProvider>, gameObjectBindInfo: __il::Gc<crate::Zenject::GameObjectCreationParameters>, installerType: __il::Gc<crate::System::Type>, extraArgs: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>);
            inst fn _ctor(container: __il::Gc<crate::Zenject::DiContainer>, prefabProvider: __il::Gc<crate::Zenject::IPrefabProvider>, gameObjectBindInfo: __il::Gc<crate::Zenject::GameObjectCreationParameters>, installerType: __il::Gc<crate::System::Type>, extraArgs: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>) = ".ctor";
        }
    }
}
