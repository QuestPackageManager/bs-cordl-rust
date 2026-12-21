use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+SubContainerCreatorByNewGameObjectInstaller")]
cordl_type! {
    #[il2cpp("Zenject", "SubContainerCreatorByNewGameObjectInstaller", feature = "Zenject+SubContainerCreatorByNewGameObjectInstaller")]
    class SubContainerCreatorByNewGameObjectInstaller: crate::Zenject::SubContainerCreatorByNewGameObjectDynamicContext {
        fields {
            pub _installerType: __il::Gc<crate::System::Type>,
            pub _extraArgs: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>,
        }
        methods {
            virtual(5) fn AddInstallers(args: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>, context: __il::Gc<crate::Zenject::GameObjectContext>);
            ctor fn New(container: __il::Gc<crate::Zenject::DiContainer>, gameObjectBindInfo: __il::Gc<crate::Zenject::GameObjectCreationParameters>, installerType: __il::Gc<crate::System::Type>, extraArgs: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>);
            inst fn _ctor(container: __il::Gc<crate::Zenject::DiContainer>, gameObjectBindInfo: __il::Gc<crate::Zenject::GameObjectCreationParameters>, installerType: __il::Gc<crate::System::Type>, extraArgs: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>) = ".ctor";
        }
    }
}
