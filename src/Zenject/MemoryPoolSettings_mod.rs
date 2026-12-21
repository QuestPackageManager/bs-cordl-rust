use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+MemoryPoolSettings")]
cordl_type! {
    #[il2cpp("Zenject", "MemoryPoolSettings", feature = "Zenject+MemoryPoolSettings")]
    class MemoryPoolSettings: __il::Il2CppObject {
        fields {
            pub InitialSize: i32,
            pub MaxSize: i32,
            pub ExpandMethod: crate::Zenject::PoolExpandMethods,
            pub ShowExpandWarning: bool,
        }
        methods {
            ctor fn New_0();
            ctor fn New_i32_i32_PoolExpandMethods__cordl_bool1(initialSize: i32, maxSize: i32, expandMethod: crate::Zenject::PoolExpandMethods, showExpandWarning: bool);
            static fn NoDomainReloadInit();
            static fn __zenCreate(P_0: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_i32_i32_PoolExpandMethods__cordl_bool1(initialSize: i32, maxSize: i32, expandMethod: crate::Zenject::PoolExpandMethods, showExpandWarning: bool) = ".ctor";
            static fn get_Default() -> __il::Gc<crate::Zenject::MemoryPoolSettings>;
            static fn set_Default(value: __il::Gc<crate::Zenject::MemoryPoolSettings>);
        }
    }
}
