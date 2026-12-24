use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+IFactory_3")]
cordl_type! {
    #[il2cpp("Zenject", "IFactory`3", feature = "Zenject+IFactory_3")]
    interface IFactory_3<TParam1, TParam2, TValue>, contract = IFactory_3_Methods {
        implements {
            crate::Zenject::IFactory,
        }
        methods {
            virtual(0) fn Create(param1: TParam1, param2: TParam2) -> TValue;
        }
    }
}
