use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+TimeZone")]
cordl_type! {
    #[il2cpp("System", "TimeZone", feature = "System+TimeZone")]
    class TimeZone: __il::Il2CppObject, contract = TimeZone_Methods {
        methods {
            static fn CalculateUtcOffset(_cordl_time: crate::System::DateTime, daylightTimes: __il::Gc<crate::System::Globalization::DaylightTime>) -> crate::System::TimeSpan;
            abstract(6) fn GetDaylightChanges(year: i32) -> __il::Gc<crate::System::Globalization::DaylightTime>;
            abstract(4) fn GetUtcOffset(_cordl_time: crate::System::DateTime) -> crate::System::TimeSpan;
            ctor fn New();
            virtual(5) fn ToLocalTime(_cordl_time: crate::System::DateTime) -> crate::System::DateTime;
            inst fn _ctor() = ".ctor";
            static fn get_CurrentTimeZone() -> __il::Gc<crate::System::TimeZone>;
            static fn get_InternalSyncObject() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
