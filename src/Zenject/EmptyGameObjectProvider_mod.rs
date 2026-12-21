use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+EmptyGameObjectProvider")]
cordl_type! {
    #[il2cpp("Zenject", "EmptyGameObjectProvider", feature = "Zenject+EmptyGameObjectProvider")]
    class EmptyGameObjectProvider: __il::Il2CppObject {
        implements {
            crate::Zenject::IProvider,
        }
        fields {
            pub _container: __il::Gc<crate::Zenject::DiContainer>,
            pub _gameObjectBindInfo: __il::Gc<crate::Zenject::GameObjectCreationParameters>,
        }
        methods {
            inst fn GetAllInstancesWithInjectSplit(context: __il::Gc<crate::Zenject::InjectContext>, args: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>, injectAction: __il::ByRefMut<__il::Gc<crate::System::Action>>, buffer: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppObject>>>);
            inst fn GetInstanceType(context: __il::Gc<crate::Zenject::InjectContext>) -> __il::Gc<crate::System::Type>;
            ctor fn New(container: __il::Gc<crate::Zenject::DiContainer>, gameObjectBindInfo: __il::Gc<crate::Zenject::GameObjectCreationParameters>);
            inst fn _ctor(container: __il::Gc<crate::Zenject::DiContainer>, gameObjectBindInfo: __il::Gc<crate::Zenject::GameObjectCreationParameters>) = ".ctor";
            inst fn get_IsCached() -> bool;
            inst fn get_TypeVariesBasedOnMemberType() -> bool;
        }
    }
}
