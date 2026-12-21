use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+DateTimeOffsetAdapter")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "DateTimeOffsetAdapter", feature = "System+Runtime+Serialization+DateTimeOffsetAdapter")]
    struct DateTimeOffsetAdapter {
        fields {
            pub utcDateTime: crate::System::DateTime,
            pub offsetMinutes: i16,
        }
        methods {
            static fn GetDateTimeOffset(value: crate::System::Runtime::Serialization::DateTimeOffsetAdapter) -> crate::System::DateTimeOffset;
            static fn GetDateTimeOffsetAdapter(value: crate::System::DateTimeOffset) -> crate::System::Runtime::Serialization::DateTimeOffsetAdapter;
            inst fn ToString(provider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(dateTime: crate::System::DateTime, offsetMinutes: i16) = ".ctor";
            inst fn get_OffsetMinutes() -> i16;
            inst fn get_UtcDateTime() -> crate::System::DateTime;
        }
    }
}
