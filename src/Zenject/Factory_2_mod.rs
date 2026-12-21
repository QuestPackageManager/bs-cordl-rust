use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+Factory_2")]
cordl_type! {
    #[il2cpp("Zenject", "Factory`2", feature = "Zenject+Factory_2")]
    class Factory_2<TParam1, TValue>: crate::Zenject::PlaceholderFactory_2<TParam1, TValue> {
        methods {
            ctor fn New();
            static fn __zenCreate(P_0: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor() = ".ctor";
        }
    }
}
