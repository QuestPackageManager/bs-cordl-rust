use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+IntrinsicAttribute")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "IntrinsicAttribute", feature = "System+Runtime+CompilerServices+IntrinsicAttribute")]
    class IntrinsicAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
