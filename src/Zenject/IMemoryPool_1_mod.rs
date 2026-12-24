use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+IMemoryPool_1")]
cordl_type! {
    #[il2cpp("Zenject", "IMemoryPool`1", feature = "Zenject+IMemoryPool_1")]
    interface IMemoryPool_1<TValue>, contract = IMemoryPool_1_Methods {
        implements {
            crate::Zenject::IDespawnableMemoryPool_1<TValue>,
            crate::Zenject::IMemoryPool,
        }
        methods {
            virtual(0) fn Spawn() -> TValue;
        }
    }
}
