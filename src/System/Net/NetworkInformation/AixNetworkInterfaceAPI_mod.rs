use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+NetworkInformation+AixNetworkInterfaceAPI")]
cordl_type! {
    #[il2cpp("System.Net.NetworkInformation", "AixNetworkInterfaceAPI", feature = "System+Net+NetworkInformation+AixNetworkInterfaceAPI")]
    class AixNetworkInterfaceAPI: crate::System::Net::NetworkInformation::UnixNetworkInterfaceAPI {
        methods {
            static fn ByteArrayCopy(dst: __il::Gc<__il::Il2CppObject>, src: __il::Gc<__il::Il2CppObject>, elements: i32);
            virtual(4) fn GetAllNetworkInterfaces() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Net::NetworkInformation::NetworkInterface>>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            static fn close(fd: i32) -> i32;
            static fn ioctl_i32_AixIoctlRequest_ByRefMut0(fd: i32, request: crate::System::Net::NetworkInformation::AixIoctlRequest, arg: __il::ByRefMut<i32>) -> i32 = "ioctl";
            static fn ioctl_i32_AixIoctlRequest_ByRefMut1(fd: i32, request: crate::System::Net::NetworkInformation::AixIoctlRequest, arg: __il::ByRefMut<crate::System::Net::NetworkInformation::AixStructs::ifconf>) -> i32 = "ioctl";
            static fn ioctl_i32_AixIoctlRequest_ByRefMut2(fd: i32, request: crate::System::Net::NetworkInformation::AixIoctlRequest, arg: __il::ByRefMut<crate::System::Net::NetworkInformation::AixStructs::ifreq_flags>) -> i32 = "ioctl";
            static fn ioctl_i32_AixIoctlRequest_ByRefMut3(fd: i32, request: crate::System::Net::NetworkInformation::AixIoctlRequest, arg: __il::ByRefMut<crate::System::Net::NetworkInformation::AixStructs::ifreq_mtu>) -> i32 = "ioctl";
            static fn socket(family: crate::System::Net::NetworkInformation::AixAddressFamily, _cordl_type: i32, protocol: i32) -> i32;
        }
    }
}
