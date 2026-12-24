use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+IMemoryPool_2")]
cordl_type! {
    #[il2cpp("Zenject", "IMemoryPool`2", feature = "Zenject+IMemoryPool_2")]
    interface IMemoryPool_2<TParam1, TValue>, contract = IMemoryPool_2_Methods {
        implements {
            crate::Zenject::IDespawnableMemoryPool_1<TValue>,
            crate::Zenject::IMemoryPool,
        }
        methods {
            virtual(0) fn Spawn(param: TParam1) -> TValue;
        }
    }
}
