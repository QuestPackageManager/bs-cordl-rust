use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Globalization+HebrewNumber")]
cordl_type! {
    #[il2cpp("System.Globalization", "HebrewNumber", feature = "System+Globalization+HebrewNumber")]
    class HebrewNumber: __il::Il2CppObject {
        types {
            #[cfg(feature = "System+Globalization+HebrewNumber+HS")]
            pub HS = crate::System::Globalization::HebrewNumber_HS;
            #[cfg(feature = "System+Globalization+HebrewNumber+HebrewToken")]
            pub HebrewToken = crate::System::Globalization::HebrewNumber_HebrewToken;
            #[cfg(feature = "System+Globalization+HebrewNumber+HebrewValue")]
            pub HebrewValue = crate::System::Globalization::HebrewNumber_HebrewValue;
        }
        methods {
            static fn IsDigit(ch: __il::Il2CppChar) -> bool;
            static fn ParseByChar(ch: __il::Il2CppChar, context: __il::ByRefMut<crate::System::Globalization::HebrewNumberParsingContext>) -> crate::System::Globalization::HebrewNumberParsingState;
            static fn ToString(Number: i32) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Globalization+HebrewNumber+HS")]
cordl_type! {
    #[il2cpp("System.Globalization", "HebrewNumber/HS")]
    enum HebrewNumber_HS: i8 {
        END = 100i8,
        S400 = 1i8,
        S400_400 = 2i8,
        S400_400_100 = 13i8,
        S400_400_DQ = 12i8,
        S400_DQ = 11i8,
        S400_X0 = 4i8,
        S400_X00 = 3i8,
        S400_X00_X0 = 6i8,
        S9 = 14i8,
        S9_DQ = 16i8,
        Start = 0i8,
        X = 8i8,
        X0 = 9i8,
        X00 = 10i8,
        X00_DQ = 5i8,
        X00_S9 = 15i8,
        X0_DQ = 7i8,
        _err = -1i8,
    }
}
#[cfg(feature = "cordl_class_System+Globalization+HebrewNumber+HebrewToken")]
cordl_type! {
    #[il2cpp("System.Globalization", "HebrewNumber/HebrewToken")]
    enum HebrewNumber_HebrewToken: i16 {
        Digit1 = 4i16,
        Digit10 = 3i16,
        Digit100 = 2i16,
        Digit200_300 = 1i16,
        Digit400 = 0i16,
        Digit6_7 = 5i16,
        Digit7 = 6i16,
        Digit9 = 7i16,
        DoubleQuote = 9i16,
        Invalid = -1i16,
        SingleQuote = 8i16,
    }
}
#[cfg(feature = "cordl_class_System+Globalization+HebrewNumber+HebrewValue")]
cordl_type! {
    #[il2cpp("System.Globalization", "HebrewNumber/HebrewValue", feature = "System+Globalization+HebrewNumber+HebrewValue")]
    struct HebrewNumber_HebrewValue {
        fields {
            pub token: crate::System::Globalization::HebrewNumber_HebrewToken,
            pub value: i16,
        }
        methods {
            inst fn _ctor(token: crate::System::Globalization::HebrewNumber_HebrewToken, value: i16) = ".ctor";
        }
    }
}
