use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+DecimalConstantAttribute")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "DecimalConstantAttribute", feature = "System+Runtime+CompilerServices+DecimalConstantAttribute")]
    class DecimalConstantAttribute: crate::System::Attribute {
        fields {
            pub _dec: crate::System::Decimal,
        }
        methods {
            ctor fn New(scale: u8, sign: u8, hi: u32, mid: u32, low: u32);
            inst fn _ctor(scale: u8, sign: u8, hi: u32, mid: u32, low: u32) = ".ctor";
            inst fn get_Value() -> crate::System::Decimal;
        }
    }
}
