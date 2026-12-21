use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Burst+BurstAuthorizedExternalMethodAttribute")]
cordl_type! {
    #[il2cpp("Unity.Burst", "BurstAuthorizedExternalMethodAttribute", feature = "Unity+Burst+BurstAuthorizedExternalMethodAttribute")]
    class BurstAuthorizedExternalMethodAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
