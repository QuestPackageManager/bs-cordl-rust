use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+FlagsAttribute")]
cordl_type! {
    #[il2cpp("System", "FlagsAttribute", feature = "System+FlagsAttribute")]
    class FlagsAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
