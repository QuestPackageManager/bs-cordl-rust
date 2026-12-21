use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Burst+CompilerServices+IgnoreWarningAttribute")]
cordl_type! {
    #[il2cpp("Unity.Burst.CompilerServices", "IgnoreWarningAttribute", feature = "Unity+Burst+CompilerServices+IgnoreWarningAttribute")]
    class IgnoreWarningAttribute: crate::System::Attribute {
        methods {
            ctor fn New(warning: i32);
            inst fn _ctor(warning: i32) = ".ctor";
        }
    }
}
