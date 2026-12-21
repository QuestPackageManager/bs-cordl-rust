use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+InteropServices+ComImportAttribute")]
cordl_type! {
    #[il2cpp("System.Runtime.InteropServices", "ComImportAttribute", feature = "System+Runtime+InteropServices+ComImportAttribute")]
    class ComImportAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
