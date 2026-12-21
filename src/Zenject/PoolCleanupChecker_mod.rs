use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+PoolCleanupChecker")]
cordl_type! {
    #[il2cpp("Zenject", "PoolCleanupChecker", feature = "Zenject+PoolCleanupChecker")]
    class PoolCleanupChecker: __il::Il2CppObject {
        implements {
            crate::Zenject::ILateDisposable,
        }
        fields {
            pub _poolFactories: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::IMemoryPool>>>,
            pub _ignoredPools: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Type>>>,
        }
        methods {
            inst fn LateDispose();
            ctor fn New(poolFactories: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::IMemoryPool>>>, ignoredPools: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Type>>>);
            static fn __zenCreate(P_0: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor(poolFactories: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::IMemoryPool>>>, ignoredPools: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Type>>>) = ".ctor";
        }
    }
}
