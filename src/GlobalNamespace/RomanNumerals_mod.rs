use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_RomanNumerals")]
cordl_type! {
    #[il2cpp("", "RomanNumerals", feature = "RomanNumerals")]
    class RomanNumerals: __il::Il2CppObject {
        methods {
            static fn ToRomanNumeralString(input: i32) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
