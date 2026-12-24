use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Globalization+TimeSpanFormat")]
cordl_type! {
    #[il2cpp("System.Globalization", "TimeSpanFormat", feature = "System+Globalization+TimeSpanFormat")]
    class TimeSpanFormat: __il::Il2CppObject {
        types {
            #[cfg(feature = "System+Globalization+TimeSpanFormat+FormatLiterals")]
            pub FormatLiterals = crate::System::Globalization::TimeSpanFormat_FormatLiterals;
            #[cfg(feature = "System+Globalization+TimeSpanFormat+Pattern")]
            pub Pattern = crate::System::Globalization::TimeSpanFormat_Pattern;
        }
        methods {
            static fn AppendNonNegativeInt32(sb: __il::Gc<crate::System::Text::StringBuilder>, n: i32, digits: i32);
            static fn Format(value: crate::System::TimeSpan, format: __il::Gc<__il::Il2CppString>, formatProvider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString>;
            static fn FormatCustomized(value: crate::System::TimeSpan, format: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, dtfi: __il::Gc<crate::System::Globalization::DateTimeFormatInfo>, result: __il::Gc<crate::System::Text::StringBuilder>) -> __il::Gc<crate::System::Text::StringBuilder>;
            static fn FormatStandard(value: crate::System::TimeSpan, isInvariant: bool, format: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, pattern: crate::System::Globalization::TimeSpanFormat_Pattern) -> __il::Gc<crate::System::Text::StringBuilder>;
            static fn FormatToBuilder(value: crate::System::TimeSpan, format: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, formatProvider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<crate::System::Text::StringBuilder>;
            static fn TryFormat(value: crate::System::TimeSpan, destination: crate::System::Span_1<__il::Il2CppChar>, charsWritten: __il::ByRefMut<i32>, format: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, formatProvider: __il::Gc<crate::System::IFormatProvider>) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_System+Globalization+TimeSpanFormat+FormatLiterals")]
cordl_type! {
    #[il2cpp("System.Globalization", "TimeSpanFormat/FormatLiterals", feature = "System+Globalization+TimeSpanFormat+FormatLiterals")]
    struct TimeSpanFormat_FormatLiterals {
        fields {
            pub AppCompatLiteral: __il::Gc<__il::Il2CppString>,
            pub dd: i32,
            pub hh: i32,
            pub mm: i32,
            pub ss: i32,
            pub ff: i32,
            pub _literals: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
        }
        methods {
            inst fn Init(format: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, useInvariantFieldLengths: bool);
            static fn InitInvariant(isNegative: bool) -> crate::System::Globalization::TimeSpanFormat_FormatLiterals;
            inst fn get_DayHourSep() -> __il::Gc<__il::Il2CppString>;
            inst fn get_End() -> __il::Gc<__il::Il2CppString>;
            inst fn get_HourMinuteSep() -> __il::Gc<__il::Il2CppString>;
            inst fn get_MinuteSecondSep() -> __il::Gc<__il::Il2CppString>;
            inst fn get_SecondFractionSep() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Start() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Globalization+TimeSpanFormat+Pattern")]
cordl_type! {
    #[il2cpp("System.Globalization", "TimeSpanFormat/Pattern")]
    enum TimeSpanFormat_Pattern: i32 {
        Full = 2i32,
        Minimum = 1i32,
        None = 0i32,
    }
}
