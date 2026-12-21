use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Sockets+UdpReceiveResult")]
cordl_type! {
    #[il2cpp("System.Net.Sockets", "UdpReceiveResult", feature = "System+Net+Sockets+UdpReceiveResult")]
    struct UdpReceiveResult {
        implements {
            crate::System::IEquatable_1<crate::System::Net::Sockets::UdpReceiveResult>,
        }
        fields {
            pub m_buffer: __il::Gc<__il::Il2CppArray<u8>>,
            pub m_remoteEndPoint: __il::Gc<crate::System::Net::IPEndPoint>,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_UdpReceiveResult1(other: crate::System::Net::Sockets::UdpReceiveResult) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn _ctor(buffer: __il::Gc<__il::Il2CppArray<u8>>, remoteEndPoint: __il::Gc<crate::System::Net::IPEndPoint>) = ".ctor";
            inst fn get_Buffer() -> __il::Gc<__il::Il2CppArray<u8>>;
        }
    }
}
