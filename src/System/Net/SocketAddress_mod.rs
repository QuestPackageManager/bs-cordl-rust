use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+SocketAddress")]
cordl_type! {
    #[il2cpp("System.Net", "SocketAddress", feature = "System+Net+SocketAddress")]
    class SocketAddress: __il::Il2CppObject {
        fields {
            pub m_Size: i32,
            pub m_Buffer: __il::Gc<__il::Il2CppArray<u8>>,
            pub m_changed: bool,
            pub m_hash: i32,
        }
        methods {
            virtual(0) fn Equals(comparand: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetIPAddress() -> __il::Gc<crate::System::Net::IPAddress>;
            inst fn GetIPEndPoint() -> __il::Gc<crate::System::Net::IPEndPoint>;
            ctor fn New_AddressFamily_i32_0(family: crate::System::Net::Sockets::AddressFamily, _cordl_size: i32);
            ctor fn New_IPAddress1(ipAddress: __il::Gc<crate::System::Net::IPAddress>);
            ctor fn New_IPAddress_i32_2(ipaddress: __il::Gc<crate::System::Net::IPAddress>, port: i32);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_AddressFamily_i32_0(family: crate::System::Net::Sockets::AddressFamily, _cordl_size: i32) = ".ctor";
            inst fn _ctor_IPAddress1(ipAddress: __il::Gc<crate::System::Net::IPAddress>) = ".ctor";
            inst fn _ctor_IPAddress_i32_2(ipaddress: __il::Gc<crate::System::Net::IPAddress>, port: i32) = ".ctor";
            inst fn get_Family() -> crate::System::Net::Sockets::AddressFamily;
            inst fn get_Item(offset: i32) -> u8;
            inst fn get_Size() -> i32;
        }
    }
}
