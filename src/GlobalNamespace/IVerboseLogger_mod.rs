use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IVerboseLogger")]
cordl_type! {
    #[il2cpp("", "IVerboseLogger", feature = "IVerboseLogger")]
    interface IVerboseLogger, contract = IVerboseLogger_Methods {
        methods {
            virtual(0) fn get_loggerPrefix() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
