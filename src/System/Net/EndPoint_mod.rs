use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+EndPoint")]
cordl_type! {
    #[il2cpp("System.Net", "EndPoint", feature = "System+Net+EndPoint")]
    class EndPoint: __il::Il2CppObject, contract = EndPoint_Methods {
        methods {
            virtual(6) fn Create(socketAddress: __il::Gc<crate::System::Net::SocketAddress>) -> __il::Gc<crate::System::Net::EndPoint>;
            ctor fn New();
            virtual(5) fn Serialize() -> __il::Gc<crate::System::Net::SocketAddress>;
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_AddressFamily() -> crate::System::Net::Sockets::AddressFamily;
        }
    }
}
