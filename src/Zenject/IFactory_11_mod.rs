use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+IFactory_11")]
cordl_type! {
    #[il2cpp("Zenject", "IFactory`11", feature = "Zenject+IFactory_11")]
    interface IFactory_11<TParam1, TParam2, TParam3, TParam4, TParam5, TParam6, TParam7, TParam8, TParam9, TParam10, TValue>, contract = IFactory_11_Methods {
        implements {
            crate::Zenject::IFactory,
        }
        methods {
            virtual(0) fn Create(param1: TParam1, param2: TParam2, param3: TParam3, param4: TParam4, param5: TParam5, param6: TParam6, param7: TParam7, param8: TParam8, param9: TParam9, param10: TParam10) -> TValue;
        }
    }
}
