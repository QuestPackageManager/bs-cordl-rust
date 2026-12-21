use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+NativeContainerIsReadOnlyAttribute")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "NativeContainerIsReadOnlyAttribute", feature = "Unity+Collections+LowLevel+Unsafe+NativeContainerIsReadOnlyAttribute")]
    class NativeContainerIsReadOnlyAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
