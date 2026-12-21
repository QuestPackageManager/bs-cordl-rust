use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+NoReflectionBakingAttribute")]
cordl_type! {
    #[il2cpp("Zenject", "NoReflectionBakingAttribute", feature = "Zenject+NoReflectionBakingAttribute")]
    class NoReflectionBakingAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
