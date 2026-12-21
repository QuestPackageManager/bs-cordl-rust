use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Utility+DateTimeExtensions")]
cordl_type! {
    #[il2cpp("Utility", "DateTimeExtensions", feature = "Utility+DateTimeExtensions")]
    class DateTimeExtensions: __il::Il2CppObject {
        methods {
            static fn GetSecondsSinceEpoch() -> i32;
            static fn UnixTimestampToUniversalDateTime(unixSecondsTimestamp: i32) -> crate::System::DateTime;
        }
    }
}
