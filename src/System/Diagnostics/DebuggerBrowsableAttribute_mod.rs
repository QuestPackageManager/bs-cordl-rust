use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Diagnostics+DebuggerBrowsableAttribute")]
cordl_type! {
    #[il2cpp("System.Diagnostics", "DebuggerBrowsableAttribute", feature = "System+Diagnostics+DebuggerBrowsableAttribute")]
    class DebuggerBrowsableAttribute: crate::System::Attribute {
        fields {
            pub state: crate::System::Diagnostics::DebuggerBrowsableState,
        }
        methods {
            ctor fn New(state: crate::System::Diagnostics::DebuggerBrowsableState);
            inst fn _ctor(state: crate::System::Diagnostics::DebuggerBrowsableState) = ".ctor";
        }
    }
}
