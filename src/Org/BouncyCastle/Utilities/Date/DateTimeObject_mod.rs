use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Utilities+Date+DateTimeObject")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Utilities.Date", "DateTimeObject", feature = "Org+BouncyCastle+Utilities+Date+DateTimeObject")]
    class DateTimeObject: __il::Il2CppObject {
        fields {
            pub dt: crate::System::DateTime,
        }
        methods {
            ctor fn New(dt: crate::System::DateTime);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(dt: crate::System::DateTime) = ".ctor";
            inst fn get_Value() -> crate::System::DateTime;
        }
    }
}
