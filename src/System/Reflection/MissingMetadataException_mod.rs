use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+MissingMetadataException")]
cordl_type! {
    #[il2cpp("System.Reflection", "MissingMetadataException", feature = "System+Reflection+MissingMetadataException")]
    class MissingMetadataException: crate::System::TypeAccessException {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
