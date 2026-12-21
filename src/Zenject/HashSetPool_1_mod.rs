use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+HashSetPool_1")]
cordl_type! {
    #[il2cpp("Zenject", "HashSetPool`1", feature = "Zenject+HashSetPool_1")]
    class HashSetPool_1<T>: crate::Zenject::StaticMemoryPool_1<__il::Gc<crate::System::Collections::Generic::HashSet_1<T>>> {
        methods {
            ctor fn New();
            static fn OnDespawned(items: __il::Gc<crate::System::Collections::Generic::HashSet_1<T>>);
            static fn OnSpawned(items: __il::Gc<crate::System::Collections::Generic::HashSet_1<T>>);
            inst fn _ctor() = ".ctor";
            static fn get_Instance() -> __il::Gc<crate::Zenject::HashSetPool_1<T>>;
        }
    }
}
