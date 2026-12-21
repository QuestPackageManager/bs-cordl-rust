use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+ResolveProvider")]
cordl_type! {
    #[il2cpp("Zenject", "ResolveProvider", feature = "Zenject+ResolveProvider")]
    class ResolveProvider: __il::Il2CppObject {
        implements {
            crate::Zenject::IProvider,
        }
        fields {
            pub _identifier: __il::Gc<__il::Il2CppObject>,
            pub _container: __il::Gc<crate::Zenject::DiContainer>,
            pub _contractType: __il::Gc<crate::System::Type>,
            pub _isOptional: bool,
            pub _source: crate::Zenject::InjectSources,
            pub _matchAll: bool,
        }
        methods {
            inst fn GetAllInstancesWithInjectSplit(context: __il::Gc<crate::Zenject::InjectContext>, args: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>, injectAction: __il::ByRefMut<__il::Gc<crate::System::Action>>, buffer: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppObject>>>);
            inst fn GetInstanceType(context: __il::Gc<crate::Zenject::InjectContext>) -> __il::Gc<crate::System::Type>;
            inst fn GetSubContext(parent: __il::Gc<crate::Zenject::InjectContext>) -> __il::Gc<crate::Zenject::InjectContext>;
            ctor fn New(contractType: __il::Gc<crate::System::Type>, container: __il::Gc<crate::Zenject::DiContainer>, identifier: __il::Gc<__il::Il2CppObject>, isOptional: bool, source: crate::Zenject::InjectSources, matchAll: bool);
            inst fn _ctor(contractType: __il::Gc<crate::System::Type>, container: __il::Gc<crate::Zenject::DiContainer>, identifier: __il::Gc<__il::Il2CppObject>, isOptional: bool, source: crate::Zenject::InjectSources, matchAll: bool) = ".ctor";
            inst fn get_IsCached() -> bool;
            inst fn get_TypeVariesBasedOnMemberType() -> bool;
        }
    }
}
