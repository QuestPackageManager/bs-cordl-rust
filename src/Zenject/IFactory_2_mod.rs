use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+IFactory_2")]
cordl_type! {
    #[il2cpp("Zenject", "IFactory`2", feature = "Zenject+IFactory_2")]
    interface IFactory_2<TParam1, TValue>, contract = IFactory_2_Methods {
        implements {
            crate::Zenject::IFactory,
        }
        methods {
            virtual(0) fn Create(param: TParam1) -> TValue;
        }
    }
}
