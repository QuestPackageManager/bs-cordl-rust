use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+AddToGameObjectComponentProviderBase")]
cordl_type! {
    #[il2cpp("Zenject", "AddToGameObjectComponentProviderBase", feature = "Zenject+AddToGameObjectComponentProviderBase")]
    class AddToGameObjectComponentProviderBase: __il::Il2CppObject, contract = AddToGameObjectComponentProviderBase_Methods {
        implements {
            crate::Zenject::IProvider,
        }
        fields {
            pub _componentType: __il::Gc<crate::System::Type>,
            pub _container: __il::Gc<crate::Zenject::DiContainer>,
            pub _extraArguments: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>,
            pub _concreteIdentifier: __il::Gc<__il::Il2CppObject>,
            pub _instantiateCallback: __il::Gc<crate::System::Action_2<__il::Gc<crate::Zenject::InjectContext>, __il::Gc<__il::Il2CppObject>>>,
        }
        methods {
            inst fn GetAllInstancesWithInjectSplit(context: __il::Gc<crate::Zenject::InjectContext>, args: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>, injectAction: __il::ByRefMut<__il::Gc<crate::System::Action>>, buffer: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppObject>>>);
            abstract(9) fn GetGameObject(context: __il::Gc<crate::Zenject::InjectContext>) -> __il::Gc<crate::UnityEngine::GameObject>;
            inst fn GetInstanceType(context: __il::Gc<crate::Zenject::InjectContext>) -> __il::Gc<crate::System::Type>;
            ctor fn New(container: __il::Gc<crate::Zenject::DiContainer>, componentType: __il::Gc<crate::System::Type>, extraArguments: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::Zenject::TypeValuePair>>, concreteIdentifier: __il::Gc<__il::Il2CppObject>, instantiateCallback: __il::Gc<crate::System::Action_2<__il::Gc<crate::Zenject::InjectContext>, __il::Gc<__il::Il2CppObject>>>);
            inst fn _ctor(container: __il::Gc<crate::Zenject::DiContainer>, componentType: __il::Gc<crate::System::Type>, extraArguments: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::Zenject::TypeValuePair>>, concreteIdentifier: __il::Gc<__il::Il2CppObject>, instantiateCallback: __il::Gc<crate::System::Action_2<__il::Gc<crate::Zenject::InjectContext>, __il::Gc<__il::Il2CppObject>>>) = ".ctor";
            inst fn get_ComponentType() -> __il::Gc<crate::System::Type>;
            inst fn get_Container() -> __il::Gc<crate::Zenject::DiContainer>;
            inst fn get_IsCached() -> bool;
            abstract(8) fn get_ShouldToggleActive() -> bool;
            inst fn get_TypeVariesBasedOnMemberType() -> bool;
        }
    }
}
