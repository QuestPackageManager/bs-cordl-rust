use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+NativeSetThreadIndexAttribute")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "NativeSetThreadIndexAttribute", feature = "Unity+Collections+LowLevel+Unsafe+NativeSetThreadIndexAttribute")]
    class NativeSetThreadIndexAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
