use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+DontCreatePropertyAttribute")]
cordl_type! {
    #[il2cpp("Unity.Properties", "DontCreatePropertyAttribute", feature = "Unity+Properties+DontCreatePropertyAttribute")]
    class DontCreatePropertyAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
