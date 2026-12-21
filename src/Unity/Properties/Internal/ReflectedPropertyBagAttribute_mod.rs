use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+Internal+ReflectedPropertyBagAttribute")]
cordl_type! {
    #[il2cpp("Unity.Properties.Internal", "ReflectedPropertyBagAttribute", feature = "Unity+Properties+Internal+ReflectedPropertyBagAttribute")]
    class ReflectedPropertyBagAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
