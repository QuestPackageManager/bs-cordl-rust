use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+IsUnmanagedAttribute")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "IsUnmanagedAttribute", feature = "System+Runtime+CompilerServices+IsUnmanagedAttribute")]
    class IsUnmanagedAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
