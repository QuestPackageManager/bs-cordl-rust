use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+IFactory_6")]
cordl_type! {
    #[il2cpp("Zenject", "IFactory`6", feature = "Zenject+IFactory_6")]
    interface IFactory_6<TParam1, TParam2, TParam3, TParam4, TParam5, TValue>, contract = IFactory_6_Methods {
        implements {
            crate::Zenject::IFactory,
        }
        methods {
            virtual(0) fn Create(param1: TParam1, param2: TParam2, param3: TParam3, param4: TParam4, param5: TParam5) -> TValue;
        }
    }
}
