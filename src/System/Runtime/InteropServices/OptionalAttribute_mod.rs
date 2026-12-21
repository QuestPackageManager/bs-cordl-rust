use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+InteropServices+OptionalAttribute")]
cordl_type! {
    #[il2cpp("System.Runtime.InteropServices", "OptionalAttribute", feature = "System+Runtime+InteropServices+OptionalAttribute")]
    class OptionalAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
