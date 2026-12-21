use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Burst+CompilerServices+SkipLocalsInitAttribute")]
cordl_type! {
    #[il2cpp("Unity.Burst.CompilerServices", "SkipLocalsInitAttribute", feature = "Unity+Burst+CompilerServices+SkipLocalsInitAttribute")]
    class SkipLocalsInitAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
