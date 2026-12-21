use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+NativeDisableParallelForRestrictionAttribute")]
cordl_type! {
    #[il2cpp("Unity.Collections", "NativeDisableParallelForRestrictionAttribute", feature = "Unity+Collections+NativeDisableParallelForRestrictionAttribute")]
    class NativeDisableParallelForRestrictionAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
