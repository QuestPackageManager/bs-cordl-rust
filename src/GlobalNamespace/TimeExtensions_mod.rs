use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TimeExtensions")]
cordl_type! {
    #[il2cpp("", "TimeExtensions", feature = "TimeExtensions")]
    class TimeExtensions: __il::Il2CppObject {
        methods {
            static fn AsUnixTime(unixTime: i64) -> crate::System::DateTime;
            static fn DaysToSeconds(days: i32) -> i32;
            static fn GetFormattedRemainingTimeTwoOfDaysHoursMinutes(timeSpan: crate::System::TimeSpan) -> __il::Gc<__il::Il2CppString>;
            static fn Hours(_cordl_time: f32) -> i32;
            static fn HoursToSeconds(hours: i32) -> i32;
            static fn Milliseconds(_cordl_time: f32) -> i32;
            static fn MinSecDurationText(duration: f32) -> __il::Gc<__il::Il2CppString>;
            static fn MinSecMillisecDurationText(duration: f32) -> __il::Gc<__il::Il2CppString>;
            static fn Minutes(_cordl_time: f32) -> i32;
            static fn MinutesToSeconds(minutes: i32) -> i32;
            static fn OneBeatDuration(bpm: f32) -> f32;
            static fn Seconds(_cordl_time: f32) -> i32;
            static fn SecondsToDays(_cordl_time: i32) -> i32;
            static fn SecondsToHours(_cordl_time: i32) -> i32;
            static fn SecondsToMinutes_f32_0(seconds: f32) -> f32 = "SecondsToMinutes";
            static fn SecondsToMinutes_i32_1(_cordl_time: i32) -> i32 = "SecondsToMinutes";
            static fn TimeToBeat(_cordl_time: f32, bpm: f32) -> f32;
            static fn ToUnixTime(dateTime: crate::System::DateTime) -> i64;
            static fn TotalDays(_cordl_time: f32) -> i32;
            static fn TotalHours(_cordl_time: f32) -> i32;
            static fn TotalMinutes(_cordl_time: f32) -> i32;
            static fn TotalSeconds(_cordl_time: f32) -> i32;
        }
    }
}
