use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+FixedBufferAttribute")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "FixedBufferAttribute", feature = "System+Runtime+CompilerServices+FixedBufferAttribute")]
    class FixedBufferAttribute: crate::System::Attribute {
        fields {
            pub _ElementType_k__BackingField: __il::Gc<crate::System::Type>,
            pub _Length_k__BackingField: i32,
        }
        methods {
            ctor fn New(elementType: __il::Gc<crate::System::Type>, length: i32);
            inst fn _ctor(elementType: __il::Gc<crate::System::Type>, length: i32) = ".ctor";
            inst fn get_ElementType() -> __il::Gc<crate::System::Type>;
            inst fn get_Length() -> i32;
        }
    }
}
