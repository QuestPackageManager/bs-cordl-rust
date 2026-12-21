use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+StaticMemoryPool_2")]
cordl_type! {
    #[il2cpp("Zenject", "StaticMemoryPool`2", feature = "Zenject+StaticMemoryPool_2")]
    class StaticMemoryPool_2<TParam1, TValue>: crate::Zenject::StaticMemoryPoolBase_1<TValue> {
        implements {
            crate::Zenject::IDespawnableMemoryPool_1<TValue>,
            crate::Zenject::IMemoryPool,
            crate::Zenject::IMemoryPool_2<TParam1, TValue>,
        }
        fields {
            pub _onSpawnMethod: __il::Gc<crate::System::Action_2<TParam1, TValue>>,
        }
        methods {
            ctor fn New(onSpawnMethod: __il::Gc<crate::System::Action_2<TParam1, TValue>>, onDespawnedMethod: __il::Gc<crate::System::Action_1<TValue>>);
            inst fn Spawn(param: TParam1) -> TValue;
            inst fn _ctor(onSpawnMethod: __il::Gc<crate::System::Action_2<TParam1, TValue>>, onDespawnedMethod: __il::Gc<crate::System::Action_1<TValue>>) = ".ctor";
            inst fn set_OnSpawnMethod(value: __il::Gc<crate::System::Action_2<TParam1, TValue>>);
        }
    }
}
