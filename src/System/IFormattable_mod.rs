use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IFormattable")]
cordl_type! {
    #[il2cpp("System", "IFormattable", feature = "System+IFormattable")]
    interface IFormattable, contract = IFormattable_Methods {
        methods {
            virtual(0) fn ToString(format: __il::Gc<__il::Il2CppString>, formatProvider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
