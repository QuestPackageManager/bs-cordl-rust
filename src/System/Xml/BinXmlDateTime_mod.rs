use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+BinXmlDateTime")]
cordl_type! {
    #[il2cpp("System.Xml", "BinXmlDateTime", feature = "System+Xml+BinXmlDateTime")]
    class BinXmlDateTime: __il::Il2CppObject, contract = BinXmlDateTime_Methods {
        methods {
            static fn BreakDownXsdDate(val: i64, yr: __il::ByRefMut<i32>, mnth: __il::ByRefMut<i32>, day: __il::ByRefMut<i32>, negTimeZone: __il::ByRefMut<bool>, hr: __il::ByRefMut<i32>, min: __il::ByRefMut<i32>);
            static fn BreakDownXsdDateTime(val: i64, yr: __il::ByRefMut<i32>, mnth: __il::ByRefMut<i32>, day: __il::ByRefMut<i32>, hr: __il::ByRefMut<i32>, min: __il::ByRefMut<i32>, sec: __il::ByRefMut<i32>, ms: __il::ByRefMut<i32>);
            static fn BreakDownXsdTime(val: i64, hr: __il::ByRefMut<i32>, min: __il::ByRefMut<i32>, sec: __il::ByRefMut<i32>, ms: __il::ByRefMut<i32>);
            static fn GetFractions_DateTime0(dt: crate::System::DateTime) -> i32 = "GetFractions";
            static fn GetFractions_DateTimeOffset1(dt: crate::System::DateTimeOffset) -> i32 = "GetFractions";
            static fn GetKatmaiDateTicks(data: __il::Gc<__il::Il2CppArray<u8>>, pos: __il::ByRefMut<i32>) -> i64;
            static fn GetKatmaiTimeTicks(data: __il::Gc<__il::Il2CppArray<u8>>, pos: __il::ByRefMut<i32>) -> i64;
            static fn GetKatmaiTimeZoneTicks(data: __il::Gc<__il::Il2CppArray<u8>>, pos: i32) -> i64;
            static fn SqlDateTimeToDateTime(dateticks: i32, timeticks: u32) -> crate::System::DateTime;
            static fn SqlDateTimeToString(dateticks: i32, timeticks: u32) -> __il::Gc<__il::Il2CppString>;
            static fn SqlSmallDateTimeToDateTime(dateticks: i16, timeticks: u16) -> crate::System::DateTime;
            static fn SqlSmallDateTimeToString(dateticks: i16, timeticks: u16) -> __il::Gc<__il::Il2CppString>;
            static fn Write2Dig(sb: __il::Gc<crate::System::Text::StringBuilder>, val: i32);
            static fn Write3Dec(sb: __il::Gc<crate::System::Text::StringBuilder>, val: i32);
            static fn Write4DigNeg(sb: __il::Gc<crate::System::Text::StringBuilder>, val: i32);
            static fn WriteDate(sb: __il::Gc<crate::System::Text::StringBuilder>, yr: i32, mnth: i32, day: i32);
            static fn WriteTime(sb: __il::Gc<crate::System::Text::StringBuilder>, hr: i32, min: i32, sec: i32, ms: i32);
            static fn WriteTimeFullPrecision(sb: __il::Gc<crate::System::Text::StringBuilder>, hr: i32, min: i32, sec: i32, fraction: i32);
            static fn WriteTimeZone_TimeSpan0(sb: __il::Gc<crate::System::Text::StringBuilder>, zone: crate::System::TimeSpan) = "WriteTimeZone";
            static fn WriteTimeZone__cordl_bool_i32_i32_1(sb: __il::Gc<crate::System::Text::StringBuilder>, negTimeZone: bool, hr: i32, min: i32) = "WriteTimeZone";
            static fn XsdDateTimeToDateTime(val: i64) -> crate::System::DateTime;
            static fn XsdDateTimeToString(val: i64) -> __il::Gc<__il::Il2CppString>;
            static fn XsdDateToDateTime(val: i64) -> crate::System::DateTime;
            static fn XsdDateToString(val: i64) -> __il::Gc<__il::Il2CppString>;
            static fn XsdKatmaiDateOffsetToDateTime(data: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) -> crate::System::DateTime;
            static fn XsdKatmaiDateOffsetToDateTimeOffset(data: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) -> crate::System::DateTimeOffset;
            static fn XsdKatmaiDateOffsetToString(data: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) -> __il::Gc<__il::Il2CppString>;
            static fn XsdKatmaiDateTimeOffsetToDateTime(data: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) -> crate::System::DateTime;
            static fn XsdKatmaiDateTimeOffsetToDateTimeOffset(data: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) -> crate::System::DateTimeOffset;
            static fn XsdKatmaiDateTimeOffsetToString(data: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) -> __il::Gc<__il::Il2CppString>;
            static fn XsdKatmaiDateTimeToDateTime(data: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) -> crate::System::DateTime;
            static fn XsdKatmaiDateTimeToString(data: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) -> __il::Gc<__il::Il2CppString>;
            static fn XsdKatmaiDateToDateTime(data: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) -> crate::System::DateTime;
            static fn XsdKatmaiDateToString(data: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) -> __il::Gc<__il::Il2CppString>;
            static fn XsdKatmaiTimeOffsetToDateTime(data: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) -> crate::System::DateTime;
            static fn XsdKatmaiTimeOffsetToDateTimeOffset(data: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) -> crate::System::DateTimeOffset;
            static fn XsdKatmaiTimeOffsetToString(data: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) -> __il::Gc<__il::Il2CppString>;
            static fn XsdKatmaiTimeToDateTime(data: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) -> crate::System::DateTime;
            static fn XsdKatmaiTimeToString(data: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) -> __il::Gc<__il::Il2CppString>;
            static fn XsdTimeToDateTime(val: i64) -> crate::System::DateTime;
            static fn XsdTimeToString(val: i64) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
