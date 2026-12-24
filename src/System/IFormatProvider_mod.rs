use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IFormatProvider")]
cordl_type! {
    #[il2cpp("System", "IFormatProvider", feature = "System+IFormatProvider")]
    interface IFormatProvider, contract = IFormatProvider_Methods {
        methods {
            virtual(0) fn GetFormat(formatType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
