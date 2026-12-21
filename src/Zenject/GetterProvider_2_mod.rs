use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+GetterProvider_2")]
cordl_type! {
    #[il2cpp("Zenject", "GetterProvider`2", feature = "Zenject+GetterProvider_2")]
    class GetterProvider_2<TObj, TResult>: __il::Il2CppObject {
        implements {
            crate::Zenject::IProvider,
        }
        fields {
            pub _container: __il::Gc<crate::Zenject::DiContainer>,
            pub _identifier: __il::Gc<__il::Il2CppObject>,
            pub _method: __il::Gc<crate::System::Func_2<TObj, TResult>>,
            pub _matchAll: bool,
            pub _sourceType: crate::Zenject::InjectSources,
        }
        methods {
            inst fn GetAllInstancesWithInjectSplit(context: __il::Gc<crate::Zenject::InjectContext>, args: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>, injectAction: __il::ByRefMut<__il::Gc<crate::System::Action>>, buffer: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppObject>>>);
            inst fn GetInstanceType(context: __il::Gc<crate::Zenject::InjectContext>) -> __il::Gc<crate::System::Type>;
            inst fn GetSubContext(parent: __il::Gc<crate::Zenject::InjectContext>) -> __il::Gc<crate::Zenject::InjectContext>;
            ctor fn New(identifier: __il::Gc<__il::Il2CppObject>, method: __il::Gc<crate::System::Func_2<TObj, TResult>>, container: __il::Gc<crate::Zenject::DiContainer>, sourceType: crate::Zenject::InjectSources, matchAll: bool);
            inst fn _ctor(identifier: __il::Gc<__il::Il2CppObject>, method: __il::Gc<crate::System::Func_2<TObj, TResult>>, container: __il::Gc<crate::Zenject::DiContainer>, sourceType: crate::Zenject::InjectSources, matchAll: bool) = ".ctor";
            inst fn get_IsCached() -> bool;
            inst fn get_TypeVariesBasedOnMemberType() -> bool;
        }
    }
}
