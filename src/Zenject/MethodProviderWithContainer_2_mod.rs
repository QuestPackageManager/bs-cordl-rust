use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+MethodProviderWithContainer_2")]
cordl_type! {
    #[il2cpp("Zenject", "MethodProviderWithContainer`2", feature = "Zenject+MethodProviderWithContainer_2")]
    class MethodProviderWithContainer_2<TParam1, TValue>: __il::Il2CppObject {
        implements {
            crate::Zenject::IProvider,
        }
        fields {
            pub _method: __il::Gc<crate::System::Func_3<__il::Gc<crate::Zenject::DiContainer>, TParam1, TValue>>,
        }
        methods {
            inst fn GetAllInstancesWithInjectSplit(context: __il::Gc<crate::Zenject::InjectContext>, args: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>, injectAction: __il::ByRefMut<__il::Gc<crate::System::Action>>, buffer: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppObject>>>);
            inst fn GetInstanceType(context: __il::Gc<crate::Zenject::InjectContext>) -> __il::Gc<crate::System::Type>;
            ctor fn New(method: __il::Gc<crate::System::Func_3<__il::Gc<crate::Zenject::DiContainer>, TParam1, TValue>>);
            inst fn _ctor(method: __il::Gc<crate::System::Func_3<__il::Gc<crate::Zenject::DiContainer>, TParam1, TValue>>) = ".ctor";
            inst fn get_IsCached() -> bool;
            inst fn get_TypeVariesBasedOnMemberType() -> bool;
        }
    }
}
