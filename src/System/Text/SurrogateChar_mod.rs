use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Text+SurrogateChar")]
cordl_type! {
    #[il2cpp("System.Text", "SurrogateChar", feature = "System+Text+SurrogateChar")]
    struct SurrogateChar {
        fields {
            pub lowChar: __il::Il2CppChar,
            pub highChar: __il::Il2CppChar,
        }
        methods {
            inst fn _ctor_Il2CppChar_Il2CppChar1(lowChar: __il::Il2CppChar, highChar: __il::Il2CppChar) = ".ctor";
            inst fn _ctor_i32_0(ch: i32) = ".ctor";
            inst fn get_Char() -> i32;
            inst fn get_HighChar() -> __il::Il2CppChar;
            inst fn get_LowChar() -> __il::Il2CppChar;
        }
    }
}
