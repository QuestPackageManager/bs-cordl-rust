use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+StaticMemoryPool_3")]
cordl_type! {
    #[il2cpp("Zenject", "StaticMemoryPool`3", feature = "Zenject+StaticMemoryPool_3")]
    class StaticMemoryPool_3<TParam1, TParam2, TValue>: crate::Zenject::StaticMemoryPoolBase_1<TValue> {
        implements {
            crate::Zenject::IDespawnableMemoryPool_1<TValue>,
            crate::Zenject::IMemoryPool,
            crate::Zenject::IMemoryPool_3<TParam1, TParam2, TValue>,
        }
        fields {
            pub _onSpawnMethod: __il::Gc<crate::System::Action_3<TParam1, TParam2, TValue>>,
        }
        methods {
            ctor fn New(onSpawnMethod: __il::Gc<crate::System::Action_3<TParam1, TParam2, TValue>>, onDespawnedMethod: __il::Gc<crate::System::Action_1<TValue>>);
            inst fn Spawn(p1: TParam1, p2: TParam2) -> TValue;
            inst fn _ctor(onSpawnMethod: __il::Gc<crate::System::Action_3<TParam1, TParam2, TValue>>, onDespawnedMethod: __il::Gc<crate::System::Action_1<TValue>>) = ".ctor";
            inst fn set_OnSpawnMethod(value: __il::Gc<crate::System::Action_3<TParam1, TParam2, TValue>>);
        }
    }
}
