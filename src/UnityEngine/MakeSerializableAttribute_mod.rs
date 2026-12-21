use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+MakeSerializableAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine", "MakeSerializableAttribute", feature = "UnityEngine+MakeSerializableAttribute")]
    class MakeSerializableAttribute: crate::System::Attribute {
        fields {
            pub serializableType: __il::Gc<crate::System::Type>,
        }
        methods {
            inst fn GetSerializableType() -> __il::Gc<crate::System::Type>;
        }
    }
}
