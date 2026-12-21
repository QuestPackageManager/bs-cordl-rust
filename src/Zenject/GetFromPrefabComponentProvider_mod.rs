use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+GetFromPrefabComponentProvider")]
cordl_type! {
    #[il2cpp("Zenject", "GetFromPrefabComponentProvider", feature = "Zenject+GetFromPrefabComponentProvider")]
    class GetFromPrefabComponentProvider: __il::Il2CppObject {
        implements {
            crate::Zenject::IProvider,
        }
        fields {
            pub _prefabInstantiator: __il::Gc<crate::Zenject::IPrefabInstantiator>,
            pub _componentType: __il::Gc<crate::System::Type>,
            pub _matchSingle: bool,
        }
        methods {
            inst fn GetAllInstancesWithInjectSplit(context: __il::Gc<crate::Zenject::InjectContext>, args: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>, injectAction: __il::ByRefMut<__il::Gc<crate::System::Action>>, buffer: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppObject>>>);
            inst fn GetInstanceType(context: __il::Gc<crate::Zenject::InjectContext>) -> __il::Gc<crate::System::Type>;
            ctor fn New(componentType: __il::Gc<crate::System::Type>, prefabInstantiator: __il::Gc<crate::Zenject::IPrefabInstantiator>, matchSingle: bool);
            inst fn _ctor(componentType: __il::Gc<crate::System::Type>, prefabInstantiator: __il::Gc<crate::Zenject::IPrefabInstantiator>, matchSingle: bool) = ".ctor";
            inst fn get_IsCached() -> bool;
            inst fn get_TypeVariesBasedOnMemberType() -> bool;
        }
    }
}
