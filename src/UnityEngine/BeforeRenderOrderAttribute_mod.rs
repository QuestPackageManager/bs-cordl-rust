use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+BeforeRenderOrderAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine", "BeforeRenderOrderAttribute", feature = "UnityEngine+BeforeRenderOrderAttribute")]
    class BeforeRenderOrderAttribute: crate::System::Attribute {
        fields {
            pub _order_k__BackingField: i32,
        }
        methods {
            ctor fn New(order: i32);
            inst fn _ctor(order: i32) = ".ctor";
            inst fn get_order() -> i32;
            inst fn set_order(value: i32);
        }
    }
}
