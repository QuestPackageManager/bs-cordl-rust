use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ICustomFormatter")]
cordl_type! {
    #[il2cpp("System", "ICustomFormatter", feature = "System+ICustomFormatter")]
    interface ICustomFormatter, contract = ICustomFormatter_Methods {
        methods {
            virtual(0) fn Format(format: __il::Gc<__il::Il2CppString>, arg: __il::Gc<__il::Il2CppObject>, formatProvider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
