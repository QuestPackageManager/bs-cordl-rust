use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+IFactory_9")]
cordl_type! {
    #[il2cpp("Zenject", "IFactory`9", feature = "Zenject+IFactory_9")]
    interface IFactory_9<TParam1, TParam2, TParam3, TParam4, TParam5, TParam6, TParam7, TParam8, TValue>, contract = IFactory_9_Methods {
        implements {
            crate::Zenject::IFactory,
        }
        methods {
            virtual(0) fn Create(param1: TParam1, param2: TParam2, param3: TParam3, param4: TParam4, param5: TParam5, param6: TParam6, param7: TParam7, param8: TParam8) -> TValue;
        }
    }
}
