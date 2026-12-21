use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Serialization+MemoryTraceWriter")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Serialization", "MemoryTraceWriter", feature = "Newtonsoft+Json+Serialization+MemoryTraceWriter")]
    class MemoryTraceWriter: __il::Il2CppObject {
        implements {
            crate::Newtonsoft::Json::Serialization::ITraceWriter,
        }
        fields {
            pub _traceMessages: __il::Gc<crate::System::Collections::Generic::Queue_1<__il::Gc<__il::Il2CppString>>>,
            pub _lock: __il::Gc<__il::Il2CppObject>,
            pub _LevelFilter_k__BackingField: crate::System::Diagnostics::TraceLevel,
        }
        methods {
            inst fn GetTraceMessages() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>;
            ctor fn New();
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn Trace(level: crate::System::Diagnostics::TraceLevel, message: __il::Gc<__il::Il2CppString>, ex: __il::Gc<crate::System::Exception>);
            inst fn _ctor() = ".ctor";
            inst fn get_LevelFilter() -> crate::System::Diagnostics::TraceLevel;
            inst fn set_LevelFilter(value: crate::System::Diagnostics::TraceLevel);
        }
    }
}
