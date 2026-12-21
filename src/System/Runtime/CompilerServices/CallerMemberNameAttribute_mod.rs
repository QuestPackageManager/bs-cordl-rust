use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+CallerMemberNameAttribute")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "CallerMemberNameAttribute", feature = "System+Runtime+CompilerServices+CallerMemberNameAttribute")]
    class CallerMemberNameAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
