use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Diagnostics+DebuggerBrowsableState")]
cordl_type! {
    #[il2cpp("System.Diagnostics", "DebuggerBrowsableState")]
    enum DebuggerBrowsableState: i32 {
        Collapsed = 2i32,
        Never = 0i32,
        RootHidden = 3i32,
    }
}
