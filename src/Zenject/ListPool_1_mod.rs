use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+ListPool_1")]
cordl_type! {
    #[il2cpp("Zenject", "ListPool`1", feature = "Zenject+ListPool_1")]
    class ListPool_1<T>: crate::Zenject::StaticMemoryPool_1<__il::Gc<crate::System::Collections::Generic::List_1<T>>> {
        methods {
            ctor fn New();
            inst fn OnDespawned(list: __il::Gc<crate::System::Collections::Generic::List_1<T>>);
            inst fn _ctor() = ".ctor";
            static fn get_Instance() -> __il::Gc<crate::Zenject::ListPool_1<T>>;
        }
    }
}
