use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+StaticMemoryPoolBaseBase_1")]
cordl_type! {
    #[il2cpp("Zenject", "StaticMemoryPoolBaseBase`1", feature = "Zenject+StaticMemoryPoolBaseBase_1")]
    class StaticMemoryPoolBaseBase_1<TValue>: __il::Il2CppObject, contract = StaticMemoryPoolBaseBase_1_Methods {
        implements {
            crate::System::IDisposable,
            crate::Zenject::IDespawnableMemoryPool_1<TValue>,
            crate::Zenject::IMemoryPool,
        }
        fields {
            pub _stack: __il::Gc<crate::System::Collections::Generic::Stack_1<TValue>>,
            pub _onDespawnedMethod: __il::Gc<crate::System::Action_1<TValue>>,
            pub _activeCount: i32,
        }
        methods {
            abstract(15) fn Alloc() -> TValue;
            inst fn Clear();
            inst fn ClearActiveCount();
            inst fn Despawn(element: TValue);
            inst fn Dispose();
            inst fn ExpandBy(numToAdd: i32);
            ctor fn New(onDespawnedMethod: __il::Gc<crate::System::Action_1<TValue>>);
            inst fn Resize(desiredPoolSize: i32);
            inst fn ResizeInternal(desiredPoolSize: i32);
            inst fn ShrinkBy(numToRemove: i32);
            inst fn SpawnInternal() -> TValue;
            inst fn Zenject_IMemoryPool_Despawn(item: __il::Gc<__il::Il2CppObject>) = "Zenject.IMemoryPool.Despawn";
            inst fn _ctor(onDespawnedMethod: __il::Gc<crate::System::Action_1<TValue>>) = ".ctor";
            inst fn get_ItemType() -> __il::Gc<crate::System::Type>;
            inst fn get_NumActive() -> i32;
            inst fn get_NumInactive() -> i32;
            inst fn get_NumTotal() -> i32;
            inst fn set_OnDespawnedMethod(value: __il::Gc<crate::System::Action_1<TValue>>);
        }
    }
}
