use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+Factory_6")]
cordl_type! {
    #[il2cpp("Zenject", "Factory`6", feature = "Zenject+Factory_6")]
    class Factory_6<TParam1, TParam2, TParam3, TParam4, TParam5, TValue>: crate::Zenject::PlaceholderFactory_6<TParam1, TParam2, TParam3, TParam4, TParam5, TValue> {
        methods {
            ctor fn New();
            static fn __zenCreate(P_0: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor() = ".ctor";
        }
    }
}
