use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+IMemoryPool_8")]
cordl_type! {
    #[il2cpp("Zenject", "IMemoryPool`8", feature = "Zenject+IMemoryPool_8")]
    interface IMemoryPool_8<TParam1, TParam2, TParam3, TParam4, TParam5, TParam6, TParam7, TValue>, contract = IMemoryPool_8_Methods {
        implements {
            crate::Zenject::IDespawnableMemoryPool_1<TValue>,
            crate::Zenject::IMemoryPool,
        }
        methods {
            virtual(0) fn Spawn(param1: TParam1, param2: TParam2, param3: TParam3, param4: TParam4, param5: TParam5, param6: TParam6, param7: TParam7) -> TValue;
        }
    }
}
