use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+InjectLocalAttribute")]
cordl_type! {
    #[il2cpp("Zenject", "InjectLocalAttribute", feature = "Zenject+InjectLocalAttribute")]
    class InjectLocalAttribute: crate::Zenject::InjectAttributeBase {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
