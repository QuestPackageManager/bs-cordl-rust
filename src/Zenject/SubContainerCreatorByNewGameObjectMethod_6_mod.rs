use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+SubContainerCreatorByNewGameObjectMethod_6")]
cordl_type! {
    #[il2cpp("Zenject", "SubContainerCreatorByNewGameObjectMethod`6", feature = "Zenject+SubContainerCreatorByNewGameObjectMethod_6")]
    class SubContainerCreatorByNewGameObjectMethod_6<TParam1, TParam2, TParam3, TParam4, TParam5, TParam6>: crate::Zenject::SubContainerCreatorByNewGameObjectDynamicContext {
        fields {
            pub _installerMethod: __il::Gc<crate::System::Action_7<__il::Gc<crate::Zenject::DiContainer>, TParam1, TParam2, TParam3, TParam4, TParam5, TParam6>>,
        }
        methods {
            virtual(5) fn AddInstallers(args: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>, context: __il::Gc<crate::Zenject::GameObjectContext>);
            ctor fn New(container: __il::Gc<crate::Zenject::DiContainer>, gameObjectBindInfo: __il::Gc<crate::Zenject::GameObjectCreationParameters>, installerMethod: __il::Gc<crate::System::Action_7<__il::Gc<crate::Zenject::DiContainer>, TParam1, TParam2, TParam3, TParam4, TParam5, TParam6>>);
            inst fn _ctor(container: __il::Gc<crate::Zenject::DiContainer>, gameObjectBindInfo: __il::Gc<crate::Zenject::GameObjectCreationParameters>, installerMethod: __il::Gc<crate::System::Action_7<__il::Gc<crate::Zenject::DiContainer>, TParam1, TParam2, TParam3, TParam4, TParam5, TParam6>>) = ".ctor";
        }
    }
}
