use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+NullableContextAttribute")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "NullableContextAttribute", feature = "System+Runtime+CompilerServices+NullableContextAttribute")]
    class NullableContextAttribute: crate::System::Attribute {
        fields {
            pub Flag: u8,
        }
        methods {
            ctor fn New(arg0: u8);
            inst fn _ctor(arg0: u8) = ".ctor";
        }
    }
}
