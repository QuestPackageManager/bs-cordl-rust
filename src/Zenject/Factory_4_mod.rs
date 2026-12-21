use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+Factory_4")]
cordl_type! {
    #[il2cpp("Zenject", "Factory`4", feature = "Zenject+Factory_4")]
    class Factory_4<TParam1, TParam2, TParam3, TValue>: crate::Zenject::PlaceholderFactory_4<TParam1, TParam2, TParam3, TValue> {
        methods {
            ctor fn New();
            static fn __zenCreate(P_0: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor() = ".ctor";
        }
    }
}
