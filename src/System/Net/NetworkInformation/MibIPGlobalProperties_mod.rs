use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+NetworkInformation+MibIPGlobalProperties")]
cordl_type! {
    #[il2cpp("System.Net.NetworkInformation", "MibIPGlobalProperties", feature = "System+Net+NetworkInformation+MibIPGlobalProperties")]
    class MibIPGlobalProperties: crate::System::Net::NetworkInformation::UnixIPGlobalProperties {
        fields {
            pub StatisticsFile: __il::Gc<__il::Il2CppString>,
            pub StatisticsFileIPv6: __il::Gc<__il::Il2CppString>,
            pub TcpFile: __il::Gc<__il::Il2CppString>,
            pub Tcp6File: __il::Gc<__il::Il2CppString>,
            pub UdpFile: __il::Gc<__il::Il2CppString>,
            pub Udp6File: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(procDir: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(procDir: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
