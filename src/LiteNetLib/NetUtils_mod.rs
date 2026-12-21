use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LiteNetLib+NetUtils")]
cordl_type! {
    #[il2cpp("LiteNetLib", "NetUtils", feature = "LiteNetLib+NetUtils")]
    class NetUtils: __il::Il2CppObject {
        methods {
            static fn GetLocalIp(addrType: crate::LiteNetLib::LocalAddrType) -> __il::Gc<__il::Il2CppString>;
            static fn GetLocalIpList_IList_1_LocalAddrType1(targetList: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<__il::Il2CppString>>>, addrType: crate::LiteNetLib::LocalAddrType) = "GetLocalIpList";
            static fn GetLocalIpList_LocalAddrType0(addrType: crate::LiteNetLib::LocalAddrType) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>> = "GetLocalIpList";
            static fn MakeEndPoint(hostStr: __il::Gc<__il::Il2CppString>, port: i32) -> __il::Gc<crate::System::Net::IPEndPoint>;
            static fn PrintInterfaceInfos();
            static fn RelativeSequenceNumber(number: i32, expected: i32) -> i32;
            static fn ResolveAddress_AddressFamily1(hostStr: __il::Gc<__il::Il2CppString>, addressFamily: crate::System::Net::Sockets::AddressFamily) -> __il::Gc<crate::System::Net::IPAddress> = "ResolveAddress";
            static fn ResolveAddress_Il2CppString0(hostStr: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Net::IPAddress> = "ResolveAddress";
            static fn ResolveAddresses(hostStr: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Net::IPAddress>>>;
        }
    }
}
