use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+SubContainerCreatorByNewGameObjectMethod")]
cordl_type! {
    #[il2cpp("Zenject", "SubContainerCreatorByNewGameObjectMethod", feature = "Zenject+SubContainerCreatorByNewGameObjectMethod")]
    class SubContainerCreatorByNewGameObjectMethod: crate::Zenject::SubContainerCreatorByNewGameObjectDynamicContext {
        fields {
            pub _installerMethod: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::DiContainer>>>,
        }
        methods {
            virtual(5) fn AddInstallers(args: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>, context: __il::Gc<crate::Zenject::GameObjectContext>);
            ctor fn New(container: __il::Gc<crate::Zenject::DiContainer>, gameObjectBindInfo: __il::Gc<crate::Zenject::GameObjectCreationParameters>, installerMethod: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::DiContainer>>>);
            inst fn _ctor(container: __il::Gc<crate::Zenject::DiContainer>, gameObjectBindInfo: __il::Gc<crate::Zenject::GameObjectCreationParameters>, installerMethod: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::DiContainer>>>) = ".ctor";
        }
    }
}
