use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Serialization+ITraceWriter")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Serialization", "ITraceWriter", feature = "Newtonsoft+Json+Serialization+ITraceWriter")]
    interface ITraceWriter, contract = ITraceWriter_Methods {
        methods {
            virtual(1) fn Trace(level: crate::System::Diagnostics::TraceLevel, message: __il::Gc<__il::Il2CppString>, ex: __il::Gc<crate::System::Exception>);
            virtual(0) fn get_LevelFilter() -> crate::System::Diagnostics::TraceLevel;
        }
    }
}
