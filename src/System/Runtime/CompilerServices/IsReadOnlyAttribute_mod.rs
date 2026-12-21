use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+IsReadOnlyAttribute")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "IsReadOnlyAttribute", feature = "System+Runtime+CompilerServices+IsReadOnlyAttribute")]
    class IsReadOnlyAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
