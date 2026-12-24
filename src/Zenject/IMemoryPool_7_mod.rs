use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+IMemoryPool_7")]
cordl_type! {
    #[il2cpp("Zenject", "IMemoryPool`7", feature = "Zenject+IMemoryPool_7")]
    interface IMemoryPool_7<TParam1, TParam2, TParam3, TParam4, TParam5, TParam6, TValue>, contract = IMemoryPool_7_Methods {
        implements {
            crate::Zenject::IDespawnableMemoryPool_1<TValue>,
            crate::Zenject::IMemoryPool,
        }
        methods {
            virtual(0) fn Spawn(param1: TParam1, param2: TParam2, param3: TParam3, param4: TParam4, param5: TParam5, param6: TParam6) -> TValue;
        }
    }
}
