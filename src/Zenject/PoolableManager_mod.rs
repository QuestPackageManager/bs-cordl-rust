use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+PoolableManager")]
cordl_type! {
    #[il2cpp("Zenject", "PoolableManager", feature = "Zenject+PoolableManager")]
    class PoolableManager: __il::Il2CppObject {
        fields {
            pub _poolables: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::IPoolable>>>,
            pub _isSpawned: bool,
        }
        types {
            #[cfg(feature = "Zenject+PoolableManager+PoolableInfo")]
            pub PoolableInfo = crate::Zenject::PoolableManager_PoolableInfo;
        }
        methods {
            inst fn CreatePoolableInfo(poolable: __il::Gc<crate::Zenject::IPoolable>, priorities: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::ModestTree::Util::ValuePair_2<__il::Gc<crate::System::Type>, i32>>>>) -> crate::Zenject::PoolableManager_PoolableInfo;
            ctor fn New(poolables: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::IPoolable>>>, priorities: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::ModestTree::Util::ValuePair_2<__il::Gc<crate::System::Type>, i32>>>>);
            inst fn TriggerOnDespawned();
            inst fn TriggerOnSpawned();
            static fn __zenCreate(P_0: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor(poolables: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::IPoolable>>>, priorities: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::ModestTree::Util::ValuePair_2<__il::Gc<crate::System::Type>, i32>>>>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Zenject+PoolableManager+PoolableInfo")]
cordl_type! {
    #[il2cpp("Zenject", "PoolableManager/PoolableInfo", feature = "Zenject+PoolableManager+PoolableInfo")]
    struct PoolableManager_PoolableInfo {
        fields {
            pub Poolable: __il::Gc<crate::Zenject::IPoolable>,
            pub Priority: i32,
        }
        methods {
            inst fn _ctor(poolable: __il::Gc<crate::Zenject::IPoolable>, priority: i32) = ".ctor";
        }
    }
}
