use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+ScriptableObjectInstanceProvider")]
cordl_type! {
    #[il2cpp("Zenject", "ScriptableObjectInstanceProvider", feature = "Zenject+ScriptableObjectInstanceProvider")]
    class ScriptableObjectInstanceProvider: __il::Il2CppObject {
        implements {
            crate::Zenject::IProvider,
        }
        fields {
            pub _container: __il::Gc<crate::Zenject::DiContainer>,
            pub _resourceType: __il::Gc<crate::System::Type>,
            pub _extraArguments: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>,
            pub _createNew: bool,
            pub _concreteIdentifier: __il::Gc<__il::Il2CppObject>,
            pub _instantiateCallback: __il::Gc<crate::System::Action_2<__il::Gc<crate::Zenject::InjectContext>, __il::Gc<__il::Il2CppObject>>>,
            pub _resource: __il::Gc<crate::UnityEngine::Object>,
        }
        methods {
            inst fn GetAllInstancesWithInjectSplit(context: __il::Gc<crate::Zenject::InjectContext>, args: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>, injectAction: __il::ByRefMut<__il::Gc<crate::System::Action>>, buffer: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppObject>>>);
            inst fn GetInstanceType(context: __il::Gc<crate::Zenject::InjectContext>) -> __il::Gc<crate::System::Type>;
            ctor fn New(resource: __il::Gc<crate::UnityEngine::Object>, resourceType: __il::Gc<crate::System::Type>, container: __il::Gc<crate::Zenject::DiContainer>, extraArguments: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::Zenject::TypeValuePair>>, createNew: bool, concreteIdentifier: __il::Gc<__il::Il2CppObject>, instantiateCallback: __il::Gc<crate::System::Action_2<__il::Gc<crate::Zenject::InjectContext>, __il::Gc<__il::Il2CppObject>>>);
            inst fn _ctor(resource: __il::Gc<crate::UnityEngine::Object>, resourceType: __il::Gc<crate::System::Type>, container: __il::Gc<crate::Zenject::DiContainer>, extraArguments: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::Zenject::TypeValuePair>>, createNew: bool, concreteIdentifier: __il::Gc<__il::Il2CppObject>, instantiateCallback: __il::Gc<crate::System::Action_2<__il::Gc<crate::Zenject::InjectContext>, __il::Gc<__il::Il2CppObject>>>) = ".ctor";
            inst fn get_IsCached() -> bool;
            inst fn get_TypeVariesBasedOnMemberType() -> bool;
        }
    }
}
