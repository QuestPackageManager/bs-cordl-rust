use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Text+SurrogateChar")]
cordl_type! {
    #[il2cpp("System.Text", "SurrogateChar", feature = "System+Text+SurrogateChar")]
    struct SurrogateChar {
        fields {
            pub lowChar: u16,
            pub highChar: u16,
        }
        methods {
            inst fn _ctor__cordl_char__cordl_char1(lowChar: char, highChar: char) = ".ctor";
            inst fn _ctor_i32_0(ch: i32) = ".ctor";
            inst fn get_Char() -> i32;
            inst fn get_HighChar() -> char;
            inst fn get_LowChar() -> char;
        }
    }
}
