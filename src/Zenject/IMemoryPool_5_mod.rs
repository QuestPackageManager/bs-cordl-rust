use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+IMemoryPool_5")]
cordl_type! {
    #[il2cpp("Zenject", "IMemoryPool`5", feature = "Zenject+IMemoryPool_5")]
    interface IMemoryPool_5<TParam1, TParam2, TParam3, TParam4, TValue>, contract = IMemoryPool_5_Methods {
        implements {
            crate::Zenject::IDespawnableMemoryPool_1<TValue>,
            crate::Zenject::IMemoryPool,
        }
        methods {
            virtual(0) fn Spawn(param1: TParam1, param2: TParam2, param3: TParam3, param4: TParam4) -> TValue;
        }
    }
}
