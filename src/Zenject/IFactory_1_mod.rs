use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+IFactory_1")]
cordl_type! {
    #[il2cpp("Zenject", "IFactory`1", feature = "Zenject+IFactory_1")]
    interface IFactory_1<TValue>, contract = IFactory_1_Methods {
        implements {
            crate::Zenject::IFactory,
        }
        methods {
            virtual(0) fn Create() -> TValue;
        }
    }
}
