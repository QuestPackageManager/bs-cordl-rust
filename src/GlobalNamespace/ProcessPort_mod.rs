use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ProcessPort")]
cordl_type! {
    #[il2cpp("", "ProcessPort", feature = "ProcessPort")]
    class ProcessPort: __il::Il2CppObject {
        fields {
            pub _processName_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _processId_k__BackingField: i32,
            pub _portNumber_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _protocol_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            static fn GetProcessesByPort(targetPort: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::ProcessPort>>>;
            static fn LookupProcess(pid: i32) -> __il::Gc<__il::Il2CppString>;
            ctor fn New();
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
            inst fn get_portNumber() -> __il::Gc<__il::Il2CppString>;
            inst fn get_processId() -> i32;
            inst fn get_processName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_protocol() -> __il::Gc<__il::Il2CppString>;
            inst fn set_portNumber(value: __il::Gc<__il::Il2CppString>);
            inst fn set_processId(value: i32);
            inst fn set_processName(value: __il::Gc<__il::Il2CppString>);
            inst fn set_protocol(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
