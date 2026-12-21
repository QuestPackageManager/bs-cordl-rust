use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+InjectAttribute")]
cordl_type! {
    #[il2cpp("Zenject", "InjectAttribute", feature = "Zenject+InjectAttribute")]
    class InjectAttribute: crate::Zenject::InjectAttributeBase {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
