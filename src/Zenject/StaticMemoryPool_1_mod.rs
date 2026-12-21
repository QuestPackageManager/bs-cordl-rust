use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+StaticMemoryPool_1")]
cordl_type! {
    #[il2cpp("Zenject", "StaticMemoryPool`1", feature = "Zenject+StaticMemoryPool_1")]
    class StaticMemoryPool_1<TValue>: crate::Zenject::StaticMemoryPoolBase_1<TValue> {
        implements {
            crate::Zenject::IDespawnableMemoryPool_1<TValue>,
            crate::Zenject::IMemoryPool,
            crate::Zenject::IMemoryPool_1<TValue>,
        }
        fields {
            pub _onSpawnMethod: __il::Gc<crate::System::Action_1<TValue>>,
        }
        methods {
            ctor fn New(onSpawnMethod: __il::Gc<crate::System::Action_1<TValue>>, onDespawnedMethod: __il::Gc<crate::System::Action_1<TValue>>, initialSize: i32);
            inst fn Spawn() -> TValue;
            inst fn _ctor(onSpawnMethod: __il::Gc<crate::System::Action_1<TValue>>, onDespawnedMethod: __il::Gc<crate::System::Action_1<TValue>>, initialSize: i32) = ".ctor";
            inst fn set_OnSpawnMethod(value: __il::Gc<crate::System::Action_1<TValue>>);
        }
    }
}
