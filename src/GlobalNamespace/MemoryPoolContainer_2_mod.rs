use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MemoryPoolContainer_2")]
cordl_type! {
    #[il2cpp("", "MemoryPoolContainer`2", feature = "MemoryPoolContainer_2")]
    class MemoryPoolContainer_2<T0, T1>: __il::Il2CppObject {
        fields {
            pub _activeItems: __il::Gc<crate::GlobalNamespace::LazyCopyHashSet_1<T1>>,
            pub _memoryPool: __il::Gc<crate::Zenject::IMemoryPool_1<T0>>,
        }
        methods {
            inst fn Despawn(item: T0);
            inst fn DespawnAll();
            inst fn DestroyAll();
            ctor fn New(memoryPool: __il::Gc<crate::Zenject::IMemoryPool_1<T0>>);
            inst fn Spawn() -> T0;
            inst fn _ctor(memoryPool: __il::Gc<crate::Zenject::IMemoryPool_1<T0>>) = ".ctor";
            inst fn get_activeItems() -> __il::Gc<crate::System::Collections::Generic::List_1<T1>>;
        }
    }
}
