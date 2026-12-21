use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XsdDuration")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XsdDuration", feature = "System+Xml+Schema+XsdDuration")]
    struct XsdDuration {
        fields {
            pub years: i32,
            pub months: i32,
            pub days: i32,
            pub hours: i32,
            pub minutes: i32,
            pub seconds: i32,
            pub nanoseconds: u32,
        }
        types {
            #[cfg(feature = "System+Xml+Schema+XsdDuration+DurationType")]
            pub DurationType = crate::System::Xml::Schema::XsdDuration_DurationType;
            #[cfg(feature = "System+Xml+Schema+XsdDuration+Parts")]
            pub Parts = crate::System::Xml::Schema::XsdDuration_Parts;
        }
        methods {
            virtual(3) fn ToString_0() -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_XsdDuration_DurationType1(durationType: crate::System::Xml::Schema::XsdDuration_DurationType) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToTimeSpan_0() -> crate::System::TimeSpan = "ToTimeSpan";
            inst fn ToTimeSpan_XsdDuration_DurationType1(durationType: crate::System::Xml::Schema::XsdDuration_DurationType) -> crate::System::TimeSpan = "ToTimeSpan";
            static fn TryParseDigits(s: __il::Gc<__il::Il2CppString>, offset: __il::ByRefMut<i32>, eatDigits: bool, result: __il::ByRefMut<i32>, numDigits: __il::ByRefMut<i32>) -> __il::Gc<__il::Il2CppString>;
            static fn TryParse_ByRefMut0(s: __il::Gc<__il::Il2CppString>, result: __il::ByRefMut<crate::System::Xml::Schema::XsdDuration>) -> __il::Gc<crate::System::Exception> = "TryParse";
            static fn TryParse_XsdDuration_DurationType_ByRefMut1(s: __il::Gc<__il::Il2CppString>, durationType: crate::System::Xml::Schema::XsdDuration_DurationType, result: __il::ByRefMut<crate::System::Xml::Schema::XsdDuration>) -> __il::Gc<crate::System::Exception> = "TryParse";
            inst fn TryToTimeSpan_ByRefMut0(result: __il::ByRefMut<crate::System::TimeSpan>) -> __il::Gc<crate::System::Exception> = "TryToTimeSpan";
            inst fn TryToTimeSpan_XsdDuration_DurationType_ByRefMut1(durationType: crate::System::Xml::Schema::XsdDuration_DurationType, result: __il::ByRefMut<crate::System::TimeSpan>) -> __il::Gc<crate::System::Exception> = "TryToTimeSpan";
            inst fn _ctor_Il2CppString3(s: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_XsdDuration_DurationType4(s: __il::Gc<__il::Il2CppString>, durationType: crate::System::Xml::Schema::XsdDuration_DurationType) = ".ctor";
            inst fn _ctor_TimeSpan1(timeSpan: crate::System::TimeSpan) = ".ctor";
            inst fn _ctor_TimeSpan_XsdDuration_DurationType2(timeSpan: crate::System::TimeSpan, durationType: crate::System::Xml::Schema::XsdDuration_DurationType) = ".ctor";
            inst fn _ctor__cordl_bool_i32_i32_i32_i32_i32_i32_i32_0(isNegative: bool, years: i32, months: i32, days: i32, hours: i32, minutes: i32, seconds: i32, nanoseconds: i32) = ".ctor";
            inst fn get_Days() -> i32;
            inst fn get_Hours() -> i32;
            inst fn get_IsNegative() -> bool;
            inst fn get_Minutes() -> i32;
            inst fn get_Months() -> i32;
            inst fn get_Nanoseconds() -> i32;
            inst fn get_Seconds() -> i32;
            inst fn get_Years() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+Schema+XsdDuration+DurationType")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XsdDuration/DurationType")]
    enum XsdDuration_DurationType: i32 {
        DayTimeDuration = 2i32,
        Duration = 0i32,
        YearMonthDuration = 1i32,
    }
}
#[cfg(feature = "cordl_class_System+Xml+Schema+XsdDuration+Parts")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XsdDuration/Parts")]
    enum XsdDuration_Parts: i32 {
        HasDays = 4i32,
        HasHours = 8i32,
        HasMinutes = 16i32,
        HasMonths = 2i32,
        HasNone = 0i32,
        HasSeconds = 32i32,
        HasYears = 1i32,
    }
}
