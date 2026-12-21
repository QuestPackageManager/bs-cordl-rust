use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+NativeDisableContainerSafetyRestrictionAttribute"
)]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "NativeDisableContainerSafetyRestrictionAttribute", feature = "Unity+Collections+LowLevel+Unsafe+NativeDisableContainerSafetyRestrictionAttribute")]
    class NativeDisableContainerSafetyRestrictionAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
