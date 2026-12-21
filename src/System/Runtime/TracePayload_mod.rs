use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+TracePayload")]
cordl_type! {
    #[il2cpp("System.Runtime", "TracePayload", feature = "System+Runtime+TracePayload")]
    struct TracePayload {
        fields {
            pub serializedException: __il::Gc<__il::Il2CppString>,
            pub eventSource: __il::Gc<__il::Il2CppString>,
            pub appDomainFriendlyName: __il::Gc<__il::Il2CppString>,
            pub extendedData: __il::Gc<__il::Il2CppString>,
            pub hostReference: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn _ctor(serializedException: __il::Gc<__il::Il2CppString>, eventSource: __il::Gc<__il::Il2CppString>, appDomainFriendlyName: __il::Gc<__il::Il2CppString>, extendedData: __il::Gc<__il::Il2CppString>, hostReference: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_AppDomainFriendlyName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_EventSource() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ExtendedData() -> __il::Gc<__il::Il2CppString>;
            inst fn get_SerializedException() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
