use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+IMemoryPool_4")]
cordl_type! {
    #[il2cpp("Zenject", "IMemoryPool`4", feature = "Zenject+IMemoryPool_4")]
    interface IMemoryPool_4<TParam1, TParam2, TParam3, TValue>, contract = IMemoryPool_4_Methods {
        implements {
            crate::Zenject::IDespawnableMemoryPool_1<TValue>,
            crate::Zenject::IMemoryPool,
        }
        methods {
            virtual(0) fn Spawn(param1: TParam1, param2: TParam2, param3: TParam3) -> TValue;
        }
    }
}
