use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+StaticMemoryPool_6")]
cordl_type! {
    #[il2cpp("Zenject", "StaticMemoryPool`6", feature = "Zenject+StaticMemoryPool_6")]
    class StaticMemoryPool_6<TParam1, TParam2, TParam3, TParam4, TParam5, TValue>: crate::Zenject::StaticMemoryPoolBase_1<TValue> {
        implements {
            crate::Zenject::IDespawnableMemoryPool_1<TValue>,
            crate::Zenject::IMemoryPool,
            crate::Zenject::IMemoryPool_6<TParam1, TParam2, TParam3, TParam4, TParam5, TValue>,
        }
        fields {
            pub _onSpawnMethod: __il::Gc<crate::System::Action_6<TParam1, TParam2, TParam3, TParam4, TParam5, TValue>>,
        }
        methods {
            ctor fn New(onSpawnMethod: __il::Gc<crate::System::Action_6<TParam1, TParam2, TParam3, TParam4, TParam5, TValue>>, onDespawnedMethod: __il::Gc<crate::System::Action_1<TValue>>);
            inst fn Spawn(p1: TParam1, p2: TParam2, p3: TParam3, p4: TParam4, p5: TParam5) -> TValue;
            inst fn _ctor(onSpawnMethod: __il::Gc<crate::System::Action_6<TParam1, TParam2, TParam3, TParam4, TParam5, TValue>>, onDespawnedMethod: __il::Gc<crate::System::Action_1<TValue>>) = ".ctor";
            inst fn set_OnSpawnMethod(value: __il::Gc<crate::System::Action_6<TParam1, TParam2, TParam3, TParam4, TParam5, TValue>>);
        }
    }
}
