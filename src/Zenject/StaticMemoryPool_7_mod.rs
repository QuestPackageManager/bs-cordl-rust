use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+StaticMemoryPool_7")]
cordl_type! {
    #[il2cpp("Zenject", "StaticMemoryPool`7", feature = "Zenject+StaticMemoryPool_7")]
    class StaticMemoryPool_7<TParam1, TParam2, TParam3, TParam4, TParam5, TParam6, TValue>: crate::Zenject::StaticMemoryPoolBase_1<TValue> {
        implements {
            crate::Zenject::IDespawnableMemoryPool_1<TValue>,
            crate::Zenject::IMemoryPool,
            crate::Zenject::IMemoryPool_7<TParam1, TParam2, TParam3, TParam4, TParam5, TParam6, TValue>,
        }
        fields {
            pub _onSpawnMethod: __il::Gc<crate::System::Action_7<TParam1, TParam2, TParam3, TParam4, TParam5, TParam6, TValue>>,
        }
        methods {
            ctor fn New(onSpawnMethod: __il::Gc<crate::System::Action_7<TParam1, TParam2, TParam3, TParam4, TParam5, TParam6, TValue>>, onDespawnedMethod: __il::Gc<crate::System::Action_1<TValue>>);
            inst fn Spawn(p1: TParam1, p2: TParam2, p3: TParam3, p4: TParam4, p5: TParam5, p6: TParam6) -> TValue;
            inst fn _ctor(onSpawnMethod: __il::Gc<crate::System::Action_7<TParam1, TParam2, TParam3, TParam4, TParam5, TParam6, TValue>>, onDespawnedMethod: __il::Gc<crate::System::Action_1<TValue>>) = ".ctor";
            inst fn set_OnSpawnMethod(value: __il::Gc<crate::System::Action_7<TParam1, TParam2, TParam3, TParam4, TParam5, TParam6, TValue>>);
        }
    }
}
