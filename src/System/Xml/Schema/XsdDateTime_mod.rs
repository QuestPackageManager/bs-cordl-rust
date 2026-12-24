use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XsdDateTime")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XsdDateTime", feature = "System+Xml+Schema+XsdDateTime")]
    struct XsdDateTime {
        fields {
            pub dt: crate::System::DateTime,
            pub extra: u32,
        }
        types {
            #[cfg(feature = "System+Xml+Schema+XsdDateTime+DateTimeTypeCode")]
            pub DateTimeTypeCode = crate::System::Xml::Schema::XsdDateTime_DateTimeTypeCode;
            #[cfg(feature = "System+Xml+Schema+XsdDateTime+Parser")]
            pub Parser = crate::System::Xml::Schema::XsdDateTime_Parser;
            #[cfg(feature = "System+Xml+Schema+XsdDateTime+XsdDateTimeKind")]
            pub XsdDateTimeKind = crate::System::Xml::Schema::XsdDateTime_XsdDateTimeKind;
        }
        methods {
            inst fn InitiateXsdDateTime(parser: crate::System::Xml::Schema::XsdDateTime_Parser);
            inst fn IntToCharArray(text: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, start: i32, value: i32, digits: i32);
            inst fn PrintDate(sb: __il::Gc<crate::System::Text::StringBuilder>);
            inst fn PrintTime(sb: __il::Gc<crate::System::Text::StringBuilder>);
            inst fn PrintZone(sb: __il::Gc<crate::System::Text::StringBuilder>);
            inst fn ShortToCharArray(text: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, start: i32, value: i32);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            static fn TryParse(text: __il::Gc<__il::Il2CppString>, kinds: crate::System::Xml::Schema::XsdDateTimeFlags, result: __il::ByRefMut<crate::System::Xml::Schema::XsdDateTime>) -> bool;
            inst fn _ctor_DateTimeOffset3(dateTimeOffset: crate::System::DateTimeOffset) = ".ctor";
            inst fn _ctor_DateTimeOffset_XsdDateTimeFlags4(dateTimeOffset: crate::System::DateTimeOffset, kinds: crate::System::Xml::Schema::XsdDateTimeFlags) = ".ctor";
            inst fn _ctor_DateTime_XsdDateTimeFlags2(dateTime: crate::System::DateTime, kinds: crate::System::Xml::Schema::XsdDateTimeFlags) = ".ctor";
            inst fn _ctor_Il2CppString_XsdDateTimeFlags0(text: __il::Gc<__il::Il2CppString>, kinds: crate::System::Xml::Schema::XsdDateTimeFlags) = ".ctor";
            inst fn _ctor_XsdDateTime_Parser1(parser: crate::System::Xml::Schema::XsdDateTime_Parser) = ".ctor";
            inst fn get_Day() -> i32;
            inst fn get_Fraction() -> i32;
            inst fn get_Hour() -> i32;
            inst fn get_InternalKind() -> crate::System::Xml::Schema::XsdDateTime_XsdDateTimeKind;
            inst fn get_InternalTypeCode() -> crate::System::Xml::Schema::XsdDateTime_DateTimeTypeCode;
            inst fn get_Minute() -> i32;
            inst fn get_Month() -> i32;
            inst fn get_Second() -> i32;
            inst fn get_Year() -> i32;
            inst fn get_ZoneHour() -> i32;
            inst fn get_ZoneMinute() -> i32;
            static fn op_Implicit_XsdDateTime0(xdt: crate::System::Xml::Schema::XsdDateTime) -> crate::System::DateTime = "op_Implicit";
            static fn op_Implicit_XsdDateTime1(xdt: crate::System::Xml::Schema::XsdDateTime) -> crate::System::DateTimeOffset = "op_Implicit";
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+Schema+XsdDateTime+DateTimeTypeCode")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XsdDateTime/DateTimeTypeCode")]
    enum XsdDateTime_DateTimeTypeCode: i32 {
        Date = 2i32,
        DateTime = 0i32,
        GDay = 6i32,
        GMonth = 7i32,
        GMonthDay = 5i32,
        GYear = 4i32,
        GYearMonth = 3i32,
        Time = 1i32,
        XdrDateTime = 8i32,
    }
}
#[cfg(feature = "cordl_class_System+Xml+Schema+XsdDateTime+Parser")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XsdDateTime/Parser", feature = "System+Xml+Schema+XsdDateTime+Parser")]
    struct XsdDateTime_Parser {
        fields {
            pub typeCode: crate::System::Xml::Schema::XsdDateTime_DateTimeTypeCode,
            pub year: i32,
            pub month: i32,
            pub day: i32,
            pub hour: i32,
            pub minute: i32,
            pub second: i32,
            pub fraction: i32,
            pub kind: crate::System::Xml::Schema::XsdDateTime_XsdDateTimeKind,
            pub zoneHour: i32,
            pub zoneMinute: i32,
            pub text: __il::Gc<__il::Il2CppString>,
            pub length: i32,
        }
        methods {
            inst fn Parse(text: __il::Gc<__il::Il2CppString>, kinds: crate::System::Xml::Schema::XsdDateTimeFlags) -> bool;
            inst fn Parse2Dig(start: i32, num: __il::ByRefMut<i32>) -> bool;
            inst fn Parse4Dig(start: i32, num: __il::ByRefMut<i32>) -> bool;
            inst fn ParseChar(start: i32, ch: __il::Il2CppChar) -> bool;
            inst fn ParseDate(start: i32) -> bool;
            inst fn ParseTime(start: __il::ByRefMut<i32>) -> bool;
            inst fn ParseTimeAndWhitespace(start: i32) -> bool;
            inst fn ParseTimeAndZoneAndWhitespace(start: i32) -> bool;
            inst fn ParseZoneAndWhitespace(start: i32) -> bool;
            static fn Test(left: crate::System::Xml::Schema::XsdDateTimeFlags, right: crate::System::Xml::Schema::XsdDateTimeFlags) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+Schema+XsdDateTime+XsdDateTimeKind")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XsdDateTime/XsdDateTimeKind")]
    enum XsdDateTime_XsdDateTimeKind: i32 {
        LocalEastOfZulu = 3i32,
        LocalWestOfZulu = 2i32,
        Unspecified = 0i32,
        Zulu = 1i32,
    }
}
