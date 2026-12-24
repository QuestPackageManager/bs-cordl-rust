use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Diagnostics+ITraceSourceStringProvider")]
cordl_type! {
    #[il2cpp("System.Runtime.Diagnostics", "ITraceSourceStringProvider", feature = "System+Runtime+Diagnostics+ITraceSourceStringProvider")]
    interface ITraceSourceStringProvider, contract = ITraceSourceStringProvider_Methods {
        methods {
            virtual(0) fn GetSourceString() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
