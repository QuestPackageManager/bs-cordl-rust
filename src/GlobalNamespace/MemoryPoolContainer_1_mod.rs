use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MemoryPoolContainer_1")]
cordl_type! {
    #[il2cpp("", "MemoryPoolContainer`1", feature = "MemoryPoolContainer_1")]
    class MemoryPoolContainer_1<T>: __il::Il2CppObject {
        fields {
            pub _activeItems: __il::Gc<crate::GlobalNamespace::LazyCopyHashSet_1<T>>,
            pub _memoryPool: __il::Gc<crate::Zenject::IMemoryPool_1<T>>,
        }
        methods {
            inst fn Despawn(item: T);
            inst fn DespawnAll();
            inst fn DestroyAll();
            ctor fn New(memoryPool: __il::Gc<crate::Zenject::IMemoryPool_1<T>>);
            inst fn Spawn() -> T;
            inst fn _ctor(memoryPool: __il::Gc<crate::Zenject::IMemoryPool_1<T>>) = ".ctor";
            inst fn get_activeItems() -> __il::Gc<crate::System::Collections::Generic::List_1<T>>;
        }
    }
}
