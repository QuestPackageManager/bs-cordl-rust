use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+TimeSpan")]
cordl_type! {
    #[il2cpp("System", "TimeSpan", feature = "System+TimeSpan")]
    struct TimeSpan {
        implements {
            crate::System::IComparable,
            crate::System::IComparable_1<crate::System::TimeSpan>,
            crate::System::IEquatable_1<crate::System::TimeSpan>,
            crate::System::IFormattable,
            crate::System::ISpanFormattable,
        }
        fields {
            pub _ticks: i64,
        }
        methods {
            inst fn Add(ts: crate::System::TimeSpan) -> crate::System::TimeSpan;
            static fn Compare(t1: crate::System::TimeSpan, t2: crate::System::TimeSpan) -> i32;
            inst fn CompareTo_Il2CppObject0(value: __il::Gc<__il::Il2CppObject>) -> i32 = "CompareTo";
            inst fn CompareTo_TimeSpan1(value: crate::System::TimeSpan) -> i32 = "CompareTo";
            inst fn Duration() -> crate::System::TimeSpan;
            virtual(0) fn Equals_Il2CppObject0(value: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_TimeSpan1(obj: crate::System::TimeSpan) -> bool = "Equals";
            static fn FromDays(value: f64) -> crate::System::TimeSpan;
            static fn FromHours(value: f64) -> crate::System::TimeSpan;
            static fn FromMilliseconds(value: f64) -> crate::System::TimeSpan;
            static fn FromMinutes(value: f64) -> crate::System::TimeSpan;
            static fn FromSeconds(value: f64) -> crate::System::TimeSpan;
            static fn FromTicks(value: i64) -> crate::System::TimeSpan;
            virtual(2) fn GetHashCode() -> i32;
            static fn Interval(value: f64, scale: i32) -> crate::System::TimeSpan;
            inst fn Negate() -> crate::System::TimeSpan;
            static fn Parse_IFormatProvider1(input: __il::Gc<__il::Il2CppString>, formatProvider: __il::Gc<crate::System::IFormatProvider>) -> crate::System::TimeSpan = "Parse";
            static fn Parse_Il2CppString0(s: __il::Gc<__il::Il2CppString>) -> crate::System::TimeSpan = "Parse";
            inst fn Subtract(ts: crate::System::TimeSpan) -> crate::System::TimeSpan;
            static fn TimeToTicks(hour: i32, minute: i32, second: i32) -> i64;
            virtual(3) fn ToString_0() -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_Il2CppString1(format: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_Il2CppString_IFormatProvider2(format: __il::Gc<__il::Il2CppString>, formatProvider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn TryFormat(destination: crate::System::Span_1<__il::Il2CppChar>, charsWritten: __il::ByRefMut<i32>, format: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, formatProvider: __il::Gc<crate::System::IFormatProvider>) -> bool;
            static fn TryParseExact(input: __il::Gc<__il::Il2CppString>, format: __il::Gc<__il::Il2CppString>, formatProvider: __il::Gc<crate::System::IFormatProvider>, result: __il::ByRefMut<crate::System::TimeSpan>) -> bool;
            inst fn _ctor_i32_i32_i32_1(hours: i32, minutes: i32, seconds: i32) = ".ctor";
            inst fn _ctor_i32_i32_i32_i32_i32_2(days: i32, hours: i32, minutes: i32, seconds: i32, milliseconds: i32) = ".ctor";
            inst fn _ctor_i64_0(ticks: i64) = ".ctor";
            inst fn get_Days() -> i32;
            inst fn get_Hours() -> i32;
            inst fn get_Milliseconds() -> i32;
            inst fn get_Minutes() -> i32;
            inst fn get_Seconds() -> i32;
            inst fn get_Ticks() -> i64;
            inst fn get_TotalDays() -> f64;
            inst fn get_TotalHours() -> f64;
            inst fn get_TotalMilliseconds() -> f64;
            inst fn get_TotalMinutes() -> f64;
            inst fn get_TotalSeconds() -> f64;
            static fn op_Addition(t1: crate::System::TimeSpan, t2: crate::System::TimeSpan) -> crate::System::TimeSpan;
            static fn op_Equality(t1: crate::System::TimeSpan, t2: crate::System::TimeSpan) -> bool;
            static fn op_GreaterThan(t1: crate::System::TimeSpan, t2: crate::System::TimeSpan) -> bool;
            static fn op_GreaterThanOrEqual(t1: crate::System::TimeSpan, t2: crate::System::TimeSpan) -> bool;
            static fn op_Inequality(t1: crate::System::TimeSpan, t2: crate::System::TimeSpan) -> bool;
            static fn op_LessThan(t1: crate::System::TimeSpan, t2: crate::System::TimeSpan) -> bool;
            static fn op_LessThanOrEqual(t1: crate::System::TimeSpan, t2: crate::System::TimeSpan) -> bool;
            static fn op_Subtraction(t1: crate::System::TimeSpan, t2: crate::System::TimeSpan) -> crate::System::TimeSpan;
            static fn op_UnaryNegation(t: crate::System::TimeSpan) -> crate::System::TimeSpan;
        }
    }
}
