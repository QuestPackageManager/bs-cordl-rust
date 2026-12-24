use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+IDespawnableMemoryPool_1")]
cordl_type! {
    #[il2cpp("Zenject", "IDespawnableMemoryPool`1", feature = "Zenject+IDespawnableMemoryPool_1")]
    interface IDespawnableMemoryPool_1<TValue>, contract = IDespawnableMemoryPool_1_Methods {
        implements {
            crate::Zenject::IMemoryPool,
        }
        methods {
            virtual(0) fn Despawn(item: TValue);
        }
    }
}
