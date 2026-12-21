use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+InteropServices+FieldOffsetAttribute")]
cordl_type! {
    #[il2cpp("System.Runtime.InteropServices", "FieldOffsetAttribute", feature = "System+Runtime+InteropServices+FieldOffsetAttribute")]
    class FieldOffsetAttribute: crate::System::Attribute {
        fields {
            pub _val: i32,
        }
        methods {
            ctor fn New(offset: i32);
            inst fn _ctor(offset: i32) = ".ctor";
        }
    }
}
