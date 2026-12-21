use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Tsp+TspValidationException")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Tsp", "TspValidationException", feature = "Org+BouncyCastle+Tsp+TspValidationException")]
    class TspValidationException: crate::Org::BouncyCastle::Tsp::TspException, fields_at = 0x8c {
        fields {
            pub failureCode: i32,
        }
        methods {
            ctor fn New_Il2CppString0(message: __il::Gc<__il::Il2CppString>);
            ctor fn New_i32_1(message: __il::Gc<__il::Il2CppString>, failureCode: i32);
            inst fn _ctor_Il2CppString0(message: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_i32_1(message: __il::Gc<__il::Il2CppString>, failureCode: i32) = ".ctor";
            inst fn get_FailureCode() -> i32;
        }
    }
}
