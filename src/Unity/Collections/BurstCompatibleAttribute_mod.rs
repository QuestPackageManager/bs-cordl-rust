use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+BurstCompatibleAttribute")]
cordl_type! {
    #[il2cpp("Unity.Collections", "BurstCompatibleAttribute", feature = "Unity+Collections+BurstCompatibleAttribute")]
    class BurstCompatibleAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
