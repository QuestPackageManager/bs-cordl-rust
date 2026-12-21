use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+ReflectionBlockedAttribute")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "ReflectionBlockedAttribute", feature = "System+Runtime+CompilerServices+ReflectionBlockedAttribute")]
    class ReflectionBlockedAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
