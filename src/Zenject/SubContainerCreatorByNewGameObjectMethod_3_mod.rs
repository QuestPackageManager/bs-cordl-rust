use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+SubContainerCreatorByNewGameObjectMethod_3")]
cordl_type! {
    #[il2cpp("Zenject", "SubContainerCreatorByNewGameObjectMethod`3", feature = "Zenject+SubContainerCreatorByNewGameObjectMethod_3")]
    class SubContainerCreatorByNewGameObjectMethod_3<TParam1, TParam2, TParam3>: crate::Zenject::SubContainerCreatorByNewGameObjectDynamicContext {
        fields {
            pub _installerMethod: __il::Gc<crate::System::Action_4<__il::Gc<crate::Zenject::DiContainer>, TParam1, TParam2, TParam3>>,
        }
        methods {
            virtual(5) fn AddInstallers(args: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>, context: __il::Gc<crate::Zenject::GameObjectContext>);
            ctor fn New(container: __il::Gc<crate::Zenject::DiContainer>, gameObjectBindInfo: __il::Gc<crate::Zenject::GameObjectCreationParameters>, installerMethod: __il::Gc<crate::System::Action_4<__il::Gc<crate::Zenject::DiContainer>, TParam1, TParam2, TParam3>>);
            inst fn _ctor(container: __il::Gc<crate::Zenject::DiContainer>, gameObjectBindInfo: __il::Gc<crate::Zenject::GameObjectCreationParameters>, installerMethod: __il::Gc<crate::System::Action_4<__il::Gc<crate::Zenject::DiContainer>, TParam1, TParam2, TParam3>>) = ".ctor";
        }
    }
}
