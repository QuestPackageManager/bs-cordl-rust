use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+IsByRefLikeAttribute")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "IsByRefLikeAttribute", feature = "System+Runtime+CompilerServices+IsByRefLikeAttribute")]
    class IsByRefLikeAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
