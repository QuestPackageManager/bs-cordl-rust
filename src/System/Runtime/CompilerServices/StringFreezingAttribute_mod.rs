use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+StringFreezingAttribute")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "StringFreezingAttribute", feature = "System+Runtime+CompilerServices+StringFreezingAttribute")]
    class StringFreezingAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
