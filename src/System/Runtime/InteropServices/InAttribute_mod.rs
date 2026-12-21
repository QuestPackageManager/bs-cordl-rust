use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+InteropServices+InAttribute")]
cordl_type! {
    #[il2cpp("System.Runtime.InteropServices", "InAttribute", feature = "System+Runtime+InteropServices+InAttribute")]
    class InAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
