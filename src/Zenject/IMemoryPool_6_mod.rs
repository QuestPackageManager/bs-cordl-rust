use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+IMemoryPool_6")]
cordl_type! {
    #[il2cpp("Zenject", "IMemoryPool`6", feature = "Zenject+IMemoryPool_6")]
    interface IMemoryPool_6<TParam1, TParam2, TParam3, TParam4, TParam5, TValue>, contract = IMemoryPool_6_Methods {
        implements {
            crate::Zenject::IDespawnableMemoryPool_1<TValue>,
            crate::Zenject::IMemoryPool,
        }
        methods {
            virtual(0) fn Spawn(param1: TParam1, param2: TParam2, param3: TParam3, param4: TParam4, param5: TParam5) -> TValue;
        }
    }
}
