use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+IFactory_10")]
cordl_type! {
    #[il2cpp("Zenject", "IFactory`10", feature = "Zenject+IFactory_10")]
    interface IFactory_10<TParam1, TParam2, TParam3, TParam4, TParam5, TParam6, TParam7, TParam8, TParam9, TValue>, contract = IFactory_10_Methods {
        implements {
            crate::Zenject::IFactory,
        }
        methods {
            virtual(0) fn Create(param1: TParam1, param2: TParam2, param3: TParam3, param4: TParam4, param5: TParam5, param6: TParam6, param7: TParam7, param8: TParam8, param9: TParam9) -> TValue;
        }
    }
}
