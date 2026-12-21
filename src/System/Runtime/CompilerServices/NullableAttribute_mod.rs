use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+NullableAttribute")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "NullableAttribute", feature = "System+Runtime+CompilerServices+NullableAttribute")]
    class NullableAttribute: crate::System::Attribute {
        fields {
            pub NullableFlags: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            ctor fn New_Il2CppArray1(arg0: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_u8_0(arg0: u8);
            inst fn _ctor_Il2CppArray1(arg0: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_u8_0(arg0: u8) = ".ctor";
        }
    }
}
