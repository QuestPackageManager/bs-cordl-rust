use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+IInitializable")]
cordl_type! {
    #[il2cpp("Zenject", "IInitializable", feature = "Zenject+IInitializable")]
    interface IInitializable, contract = IInitializable_Methods {
        methods {
            virtual(0) fn Initialize();
        }
    }
}
