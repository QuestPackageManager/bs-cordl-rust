use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+MethodProviderWithContainer_1")]
cordl_type! {
    #[il2cpp("Zenject", "MethodProviderWithContainer`1", feature = "Zenject+MethodProviderWithContainer_1")]
    class MethodProviderWithContainer_1<TValue>: __il::Il2CppObject {
        implements {
            crate::Zenject::IProvider,
        }
        fields {
            pub _method: __il::Gc<crate::System::Func_2<__il::Gc<crate::Zenject::DiContainer>, TValue>>,
        }
        methods {
            inst fn GetAllInstancesWithInjectSplit(context: __il::Gc<crate::Zenject::InjectContext>, args: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>, injectAction: __il::ByRefMut<__il::Gc<crate::System::Action>>, buffer: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppObject>>>);
            inst fn GetInstanceType(context: __il::Gc<crate::Zenject::InjectContext>) -> __il::Gc<crate::System::Type>;
            ctor fn New(method: __il::Gc<crate::System::Func_2<__il::Gc<crate::Zenject::DiContainer>, TValue>>);
            inst fn _ctor(method: __il::Gc<crate::System::Func_2<__il::Gc<crate::Zenject::DiContainer>, TValue>>) = ".ctor";
            inst fn get_IsCached() -> bool;
            inst fn get_TypeVariesBasedOnMemberType() -> bool;
        }
    }
}
