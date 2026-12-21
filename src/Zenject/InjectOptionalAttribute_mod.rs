use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+InjectOptionalAttribute")]
cordl_type! {
    #[il2cpp("Zenject", "InjectOptionalAttribute", feature = "Zenject+InjectOptionalAttribute")]
    class InjectOptionalAttribute: crate::Zenject::InjectAttributeBase {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
