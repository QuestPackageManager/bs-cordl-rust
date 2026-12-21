use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Diagnostics+StackTraceHiddenAttribute")]
cordl_type! {
    #[il2cpp("System.Diagnostics", "StackTraceHiddenAttribute", feature = "System+Diagnostics+StackTraceHiddenAttribute")]
    class StackTraceHiddenAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
