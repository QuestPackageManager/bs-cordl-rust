use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+NativeDisableUnsafePtrRestrictionAttribute"
)]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "NativeDisableUnsafePtrRestrictionAttribute", feature = "Unity+Collections+LowLevel+Unsafe+NativeDisableUnsafePtrRestrictionAttribute")]
    class NativeDisableUnsafePtrRestrictionAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
