use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Channels+CADSerializer")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Channels", "CADSerializer", feature = "System+Runtime+Remoting+Channels+CADSerializer")]
    class CADSerializer: __il::Il2CppObject {
        methods {
            static fn DeserializeMessage(mem: __il::Gc<crate::System::IO::MemoryStream>, msg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMethodCallMessage>) -> __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>;
            static fn DeserializeObject(mem: __il::Gc<crate::System::IO::MemoryStream>) -> __il::Gc<__il::Il2CppObject>;
            static fn DeserializeObjectSafe(mem: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppObject>;
            static fn SerializeMessage(msg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>) -> __il::Gc<crate::System::IO::MemoryStream>;
            static fn SerializeObject(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IO::MemoryStream>;
        }
    }
}
