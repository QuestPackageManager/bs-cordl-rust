use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+NativeContainerSupportsMinMaxWriteRestrictionAttribute"
)]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "NativeContainerSupportsMinMaxWriteRestrictionAttribute", feature = "Unity+Collections+LowLevel+Unsafe+NativeContainerSupportsMinMaxWriteRestrictionAttribute")]
    class NativeContainerSupportsMinMaxWriteRestrictionAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
