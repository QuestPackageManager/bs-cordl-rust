use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+DateTimeRawInfo")]
cordl_type! {
    #[il2cpp("System", "DateTimeRawInfo", feature = "System+DateTimeRawInfo")]
    struct DateTimeRawInfo {
        fields {
            pub num: __il::Gc<__il::Il2CppObject>,
            pub numCount: i32,
            pub month: i32,
            pub year: i32,
            pub dayOfWeek: i32,
            pub era: i32,
            pub timeMark: crate::System::DateTimeParse_TM,
            pub fraction: f64,
            pub hasSameDateAndTimeSeparators: bool,
        }
        methods {
            inst fn AddNumber(value: i32);
            inst fn GetNumber(index: i32) -> i32;
            inst fn Init(numberBuffer: __il::Gc<__il::Il2CppObject>);
        }
    }
}
