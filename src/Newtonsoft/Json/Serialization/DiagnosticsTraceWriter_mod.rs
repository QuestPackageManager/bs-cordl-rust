use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Serialization+DiagnosticsTraceWriter")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Serialization", "DiagnosticsTraceWriter", feature = "Newtonsoft+Json+Serialization+DiagnosticsTraceWriter")]
    class DiagnosticsTraceWriter: __il::Il2CppObject {
        implements {
            crate::Newtonsoft::Json::Serialization::ITraceWriter,
        }
        fields {
            pub _LevelFilter_k__BackingField: crate::System::Diagnostics::TraceLevel,
        }
        methods {
            inst fn GetTraceEventType(level: crate::System::Diagnostics::TraceLevel) -> crate::System::Diagnostics::TraceEventType;
            ctor fn New();
            inst fn Trace(level: crate::System::Diagnostics::TraceLevel, message: __il::Gc<__il::Il2CppString>, ex: __il::Gc<crate::System::Exception>);
            inst fn _ctor() = ".ctor";
            inst fn get_LevelFilter() -> crate::System::Diagnostics::TraceLevel;
            inst fn set_LevelFilter(value: crate::System::Diagnostics::TraceLevel);
        }
    }
}
