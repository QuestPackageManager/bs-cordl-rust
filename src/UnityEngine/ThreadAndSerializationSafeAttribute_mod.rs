use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ThreadAndSerializationSafeAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine", "ThreadAndSerializationSafeAttribute", feature = "UnityEngine+ThreadAndSerializationSafeAttribute")]
    class ThreadAndSerializationSafeAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
