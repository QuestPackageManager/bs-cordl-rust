use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+IFactory_4")]
cordl_type! {
    #[il2cpp("Zenject", "IFactory`4", feature = "Zenject+IFactory_4")]
    interface IFactory_4<TParam1, TParam2, TParam3, TValue>, contract = IFactory_4_Methods {
        implements {
            crate::Zenject::IFactory,
        }
        methods {
            virtual(0) fn Create(param1: TParam1, param2: TParam2, param3: TParam3) -> TValue;
        }
    }
}
