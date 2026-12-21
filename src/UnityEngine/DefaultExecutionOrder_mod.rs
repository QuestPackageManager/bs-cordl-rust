use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+DefaultExecutionOrder")]
cordl_type! {
    #[il2cpp("UnityEngine", "DefaultExecutionOrder", feature = "UnityEngine+DefaultExecutionOrder")]
    class DefaultExecutionOrder: crate::System::Attribute {
        fields {
            pub m_Order: i32,
        }
        methods {
            ctor fn New(order: i32);
            inst fn _ctor(order: i32) = ".ctor";
            inst fn get_order() -> i32;
        }
    }
}
