use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+ExtensionAttribute")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "ExtensionAttribute", feature = "System+Runtime+CompilerServices+ExtensionAttribute")]
    class ExtensionAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
