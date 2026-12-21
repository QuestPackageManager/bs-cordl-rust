use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+NativeContainerAttribute")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "NativeContainerAttribute", feature = "Unity+Collections+LowLevel+Unsafe+NativeContainerAttribute")]
    class NativeContainerAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
