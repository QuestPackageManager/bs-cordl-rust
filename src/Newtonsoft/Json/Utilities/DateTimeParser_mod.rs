use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Utilities+DateTimeParser")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Utilities", "DateTimeParser", feature = "Newtonsoft+Json+Utilities+DateTimeParser")]
    struct DateTimeParser {
        fields {
            pub Year: i32,
            pub Month: i32,
            pub Day: i32,
            pub Hour: i32,
            pub Minute: i32,
            pub Second: i32,
            pub Fraction: i32,
            pub ZoneHour: i32,
            pub ZoneMinute: i32,
            pub Zone: crate::Newtonsoft::Json::Utilities::ParserTimeZone,
            pub _text: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>,
            pub _end: i32,
        }
        consts {
            MaxFractionDigits: i16 = 7i16;
        }
        methods {
            inst fn Parse(text: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, startIndex: i32, length: i32) -> bool;
            inst fn Parse2Digit(start: i32, num: __il::ByRefMut<i32>) -> bool;
            inst fn Parse4Digit(start: i32, num: __il::ByRefMut<i32>) -> bool;
            inst fn ParseChar(start: i32, ch: __il::Il2CppChar) -> bool;
            inst fn ParseDate(start: i32) -> bool;
            inst fn ParseTime(start: __il::ByRefMut<i32>) -> bool;
            inst fn ParseTimeAndZoneAndWhitespace(start: i32) -> bool;
            inst fn ParseZone(start: i32) -> bool;
        }
    }
}
