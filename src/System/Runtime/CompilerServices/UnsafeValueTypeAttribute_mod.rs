use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+UnsafeValueTypeAttribute")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "UnsafeValueTypeAttribute", feature = "System+Runtime+CompilerServices+UnsafeValueTypeAttribute")]
    class UnsafeValueTypeAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
