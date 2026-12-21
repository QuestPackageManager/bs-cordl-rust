use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+InteropServices+OutAttribute")]
cordl_type! {
    #[il2cpp("System.Runtime.InteropServices", "OutAttribute", feature = "System+Runtime+InteropServices+OutAttribute")]
    class OutAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
