use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Diagnostics+CodeAnalysis+NotNullAttribute")]
cordl_type! {
    #[il2cpp("System.Diagnostics.CodeAnalysis", "NotNullAttribute", feature = "System+Diagnostics+CodeAnalysis+NotNullAttribute")]
    class NotNullAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
