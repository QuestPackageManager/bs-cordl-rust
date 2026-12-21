use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Diagnostics+DebuggerNonUserCodeAttribute")]
cordl_type! {
    #[il2cpp("System.Diagnostics", "DebuggerNonUserCodeAttribute", feature = "System+Diagnostics+DebuggerNonUserCodeAttribute")]
    class DebuggerNonUserCodeAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
