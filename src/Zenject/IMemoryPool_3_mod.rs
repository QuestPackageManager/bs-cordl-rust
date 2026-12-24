use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+IMemoryPool_3")]
cordl_type! {
    #[il2cpp("Zenject", "IMemoryPool`3", feature = "Zenject+IMemoryPool_3")]
    interface IMemoryPool_3<TParam1, TParam2, TValue>, contract = IMemoryPool_3_Methods {
        implements {
            crate::Zenject::IDespawnableMemoryPool_1<TValue>,
            crate::Zenject::IMemoryPool,
        }
        methods {
            virtual(0) fn Spawn(param1: TParam1, param2: TParam2) -> TValue;
        }
    }
}
