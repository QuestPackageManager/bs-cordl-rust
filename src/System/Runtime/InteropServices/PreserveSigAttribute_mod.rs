use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+InteropServices+PreserveSigAttribute")]
cordl_type! {
    #[il2cpp("System.Runtime.InteropServices", "PreserveSigAttribute", feature = "System+Runtime+InteropServices+PreserveSigAttribute")]
    class PreserveSigAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
