use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+IPEndPoint")]
cordl_type! {
    #[il2cpp("System.Net", "IPEndPoint", feature = "System+Net+IPEndPoint")]
    class IPEndPoint: crate::System::Net::EndPoint {
        fields {
            pub _address: __il::Gc<crate::System::Net::IPAddress>,
            pub _port: i32,
        }
        consts {
            AnyPort: i32 = 0i32;
            MaxPort: i32 = 65535i32;
            MinPort: i32 = 0i32;
        }
        methods {
            virtual(6) fn Create(socketAddress: __il::Gc<crate::System::Net::SocketAddress>) -> __il::Gc<crate::System::Net::EndPoint>;
            virtual(0) fn Equals(comparand: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New(address: __il::Gc<crate::System::Net::IPAddress>, port: i32);
            virtual(5) fn Serialize() -> __il::Gc<crate::System::Net::SocketAddress>;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(address: __il::Gc<crate::System::Net::IPAddress>, port: i32) = ".ctor";
            inst fn get_Address() -> __il::Gc<crate::System::Net::IPAddress>;
            virtual(4) fn get_AddressFamily() -> crate::System::Net::Sockets::AddressFamily;
            inst fn get_Port() -> i32;
        }
    }
}
