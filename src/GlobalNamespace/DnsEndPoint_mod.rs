use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_DnsEndPoint")]
cordl_type! {
    #[il2cpp("", "DnsEndPoint", feature = "DnsEndPoint")]
    class DnsEndPoint: __il::Il2CppObject {
        implements {
            crate::System::IEquatable_1<__il::Gc<crate::GlobalNamespace::DnsEndPoint>>,
        }
        fields {
            pub hostName: __il::Gc<__il::Il2CppString>,
            pub port: i32,
            pub _getEndPointTask: __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::System::Net::IPEndPoint>>>,
        }
        methods {
            inst fn Equals_DnsEndPoint1(other: __il::Gc<crate::GlobalNamespace::DnsEndPoint>) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn GetEndPoint() -> __il::Gc<crate::System::Net::IPEndPoint>;
            inst fn GetEndPointAsync(taskUtility: __il::Gc<crate::BGNet::Core::ITaskUtility>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::System::Net::IPEndPoint>>>;
            inst fn GetEndPointInternal() -> __il::Gc<crate::System::Net::IPEndPoint>;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New_IPEndPoint1(endPoint: __il::Gc<crate::System::Net::IPEndPoint>);
            ctor fn New_Il2CppString_i32_0(hostName: __il::Gc<__il::Il2CppString>, port: i32);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_IPEndPoint1(endPoint: __il::Gc<crate::System::Net::IPEndPoint>) = ".ctor";
            inst fn _ctor_Il2CppString_i32_0(hostName: __il::Gc<__il::Il2CppString>, port: i32) = ".ctor";
            inst fn get_endPoint() -> __il::Gc<crate::System::Net::IPEndPoint>;
        }
    }
}
