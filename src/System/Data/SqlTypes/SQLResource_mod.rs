use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+SqlTypes+SQLResource")]
cordl_type! {
    #[il2cpp("System.Data.SqlTypes", "SQLResource", feature = "System+Data+SqlTypes+SQLResource")]
    class SQLResource: __il::Il2CppObject {
        methods {
            static fn InvalidOpStreamClosed(method: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn InvalidOpStreamNonReadable(method: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn InvalidOpStreamNonSeekable(method: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn InvalidOpStreamNonWritable(method: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn get_ArithOverflowMessage() -> __il::Gc<__il::Il2CppString>;
            static fn get_CompareDiffCollationMessage() -> __il::Gc<__il::Il2CppString>;
            static fn get_ConcatDiffCollationMessage() -> __il::Gc<__il::Il2CppString>;
            static fn get_ConversionOverflowMessage() -> __il::Gc<__il::Il2CppString>;
            static fn get_DateTimeOverflowMessage() -> __il::Gc<__il::Il2CppString>;
            static fn get_DivideByZeroMessage() -> __il::Gc<__il::Il2CppString>;
            static fn get_FormatMessage() -> __il::Gc<__il::Il2CppString>;
            static fn get_InvalidPrecScaleMessage() -> __il::Gc<__il::Il2CppString>;
            static fn get_NullString() -> __il::Gc<__il::Il2CppString>;
            static fn get_NullValueMessage() -> __il::Gc<__il::Il2CppString>;
            static fn get_TimeZoneSpecifiedMessage() -> __il::Gc<__il::Il2CppString>;
            static fn get_TruncationMessage() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
