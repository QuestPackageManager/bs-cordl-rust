use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Burst+BurstDiscardAttribute")]
cordl_type! {
    #[il2cpp("Unity.Burst", "BurstDiscardAttribute", feature = "Unity+Burst+BurstDiscardAttribute")]
    class BurstDiscardAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
