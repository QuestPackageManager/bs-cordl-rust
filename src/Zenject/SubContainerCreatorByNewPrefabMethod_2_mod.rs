use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+SubContainerCreatorByNewPrefabMethod_2")]
cordl_type! {
    #[il2cpp("Zenject", "SubContainerCreatorByNewPrefabMethod`2", feature = "Zenject+SubContainerCreatorByNewPrefabMethod_2")]
    class SubContainerCreatorByNewPrefabMethod_2<TParam1, TParam2>: crate::Zenject::SubContainerCreatorByNewPrefabDynamicContext {
        fields {
            pub _installerMethod: __il::Gc<crate::System::Action_3<__il::Gc<crate::Zenject::DiContainer>, TParam1, TParam2>>,
        }
        methods {
            virtual(5) fn AddInstallers(args: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>, context: __il::Gc<crate::Zenject::GameObjectContext>);
            ctor fn New(container: __il::Gc<crate::Zenject::DiContainer>, prefabProvider: __il::Gc<crate::Zenject::IPrefabProvider>, gameObjectBindInfo: __il::Gc<crate::Zenject::GameObjectCreationParameters>, installerMethod: __il::Gc<crate::System::Action_3<__il::Gc<crate::Zenject::DiContainer>, TParam1, TParam2>>);
            inst fn _ctor(container: __il::Gc<crate::Zenject::DiContainer>, prefabProvider: __il::Gc<crate::Zenject::IPrefabProvider>, gameObjectBindInfo: __il::Gc<crate::Zenject::GameObjectCreationParameters>, installerMethod: __il::Gc<crate::System::Action_3<__il::Gc<crate::Zenject::DiContainer>, TParam1, TParam2>>) = ".ctor";
        }
    }
}
