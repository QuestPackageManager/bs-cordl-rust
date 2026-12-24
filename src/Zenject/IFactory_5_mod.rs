use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+IFactory_5")]
cordl_type! {
    #[il2cpp("Zenject", "IFactory`5", feature = "Zenject+IFactory_5")]
    interface IFactory_5<TParam1, TParam2, TParam3, TParam4, TValue>, contract = IFactory_5_Methods {
        implements {
            crate::Zenject::IFactory,
        }
        methods {
            virtual(0) fn Create(param1: TParam1, param2: TParam2, param3: TParam3, param4: TParam4) -> TValue;
        }
    }
}
