use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Diagnostics+CodeAnalysis+AllowNullAttribute")]
cordl_type! {
    #[il2cpp("System.Diagnostics.CodeAnalysis", "AllowNullAttribute", feature = "System+Diagnostics+CodeAnalysis+AllowNullAttribute")]
    class AllowNullAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
