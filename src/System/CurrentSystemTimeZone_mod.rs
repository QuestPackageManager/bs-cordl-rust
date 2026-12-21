use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+CurrentSystemTimeZone")]
cordl_type! {
    #[il2cpp("System", "CurrentSystemTimeZone", feature = "System+CurrentSystemTimeZone")]
    class CurrentSystemTimeZone: crate::System::TimeZone {
        fields {
            pub m_ticksOffset: i64,
            pub m_standardName: __il::Gc<__il::Il2CppString>,
            pub m_daylightName: __il::Gc<__il::Il2CppString>,
            pub m_CachedDaylightChanges: __il::Gc<crate::System::Collections::Hashtable>,
        }
        methods {
            static fn CreateDaylightChanges(year: i32) -> __il::Gc<crate::System::Globalization::DaylightTime>;
            inst fn GetCachedDaylightChanges(year: i32) -> __il::Gc<crate::System::Globalization::DaylightTime>;
            virtual(6) fn GetDaylightChanges(year: i32) -> __il::Gc<crate::System::Globalization::DaylightTime>;
            static fn GetTimeZoneData(year: i32, data: __il::ByRefMut<__il::Gc<__il::Il2CppArray<i64>>>, names: __il::ByRefMut<__il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>>, daylight_inverted: __il::ByRefMut<bool>) -> bool;
            virtual(4) fn GetUtcOffset(_cordl_time: crate::System::DateTime) -> crate::System::TimeSpan;
            inst fn GetUtcOffsetFromUniversalTime(_cordl_time: crate::System::DateTime, isAmbiguousLocalDst: __il::ByRefMut<bool>) -> i64;
            ctor fn New();
            virtual(5) fn ToLocalTime(_cordl_time: crate::System::DateTime) -> crate::System::DateTime;
            inst fn _ctor() = ".ctor";
        }
    }
}
