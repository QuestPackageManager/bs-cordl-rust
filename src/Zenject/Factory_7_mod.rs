use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+Factory_7")]
cordl_type! {
    #[il2cpp("Zenject", "Factory`7", feature = "Zenject+Factory_7")]
    class Factory_7<TParam1, TParam2, TParam3, TParam4, TParam5, TParam6, TValue>: crate::Zenject::PlaceholderFactory_7<TParam1, TParam2, TParam3, TParam4, TParam5, TParam6, TValue> {
        methods {
            ctor fn New();
            static fn __zenCreate(P_0: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor() = ".ctor";
        }
    }
}
