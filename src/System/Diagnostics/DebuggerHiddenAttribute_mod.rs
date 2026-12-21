use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Diagnostics+DebuggerHiddenAttribute")]
cordl_type! {
    #[il2cpp("System.Diagnostics", "DebuggerHiddenAttribute", feature = "System+Diagnostics+DebuggerHiddenAttribute")]
    class DebuggerHiddenAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
