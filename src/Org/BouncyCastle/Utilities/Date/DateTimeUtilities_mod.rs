use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Utilities+Date+DateTimeUtilities")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Utilities.Date", "DateTimeUtilities", feature = "Org+BouncyCastle+Utilities+Date+DateTimeUtilities")]
    class DateTimeUtilities: __il::Il2CppObject {
        methods {
            static fn CurrentUnixMs() -> i64;
            static fn DateTimeToUnixMs(dateTime: crate::System::DateTime) -> i64;
            ctor fn New();
            static fn UnixMsToDateTime(unixMs: i64) -> crate::System::DateTime;
            inst fn _ctor() = ".ctor";
        }
    }
}
