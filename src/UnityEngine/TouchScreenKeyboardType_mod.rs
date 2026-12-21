use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TouchScreenKeyboardType")]
cordl_type! {
    #[il2cpp("UnityEngine", "TouchScreenKeyboardType")]
    enum TouchScreenKeyboardType: i32 {
        ASCIICapable = 1i32,
        DecimalPad = 11i32,
        Default = 0i32,
        EmailAddress = 7i32,
        NamePhonePad = 6i32,
        NintendoNetworkAccount = 8i32,
        NumberPad = 4i32,
        NumbersAndPunctuation = 2i32,
        OneTimeCode = 12i32,
        PhonePad = 5i32,
        Search = 10i32,
        Social = 9i32,
        URL = 3i32,
    }
}
