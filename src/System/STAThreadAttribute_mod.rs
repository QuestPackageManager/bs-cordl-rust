use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+STAThreadAttribute")]
cordl_type! {
    #[il2cpp("System", "STAThreadAttribute", feature = "System+STAThreadAttribute")]
    class STAThreadAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
