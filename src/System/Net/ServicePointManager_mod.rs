use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+ServicePointManager")]
cordl_type! {
    #[il2cpp("System.Net", "ServicePointManager", feature = "System+Net+ServicePointManager")]
    class ServicePointManager: __il::Il2CppObject {
        types {
            #[cfg(feature = "System+Net+ServicePointManager+SPKey")]
            pub SPKey = crate::System::Net::ServicePointManager_SPKey;
        }
        methods {
            static fn CloseConnectionGroup(connectionGroupName: __il::Gc<__il::Il2CppString>);
            static fn FindServicePoint_IWebProxy1(address: __il::Gc<crate::System::Uri>, proxy: __il::Gc<crate::System::Net::IWebProxy>) -> __il::Gc<crate::System::Net::ServicePoint> = "FindServicePoint";
            static fn FindServicePoint_Uri0(address: __il::Gc<crate::System::Uri>) -> __il::Gc<crate::System::Net::ServicePoint> = "FindServicePoint";
            static fn GetLegacyCertificatePolicy() -> __il::Gc<crate::System::Net::ICertificatePolicy>;
            static fn RemoveServicePoint(sp: __il::Gc<crate::System::Net::ServicePoint>);
            static fn get_CheckCertificateRevocationList() -> bool;
            static fn get_DnsRefreshTimeout() -> i32;
            static fn get_SecurityProtocol() -> crate::System::Net::SecurityProtocolType;
            static fn get_ServerCertValidationCallback() -> __il::Gc<crate::System::Net::ServerCertValidationCallback>;
            static fn get_ServerCertificateValidationCallback() -> __il::Gc<crate::System::Net::Security::RemoteCertificateValidationCallback>;
            static fn set_DefaultConnectionLimit(value: i32);
            static fn set_Expect100Continue(value: bool);
            static fn set_ServerCertificateValidationCallback(value: __il::Gc<crate::System::Net::Security::RemoteCertificateValidationCallback>);
        }
    }
}
#[cfg(feature = "cordl_class_System+Net+ServicePointManager+SPKey")]
cordl_type! {
    #[il2cpp("System.Net", "ServicePointManager/SPKey", feature = "System+Net+ServicePointManager+SPKey")]
    class ServicePointManager_SPKey: __il::Il2CppObject {
        fields {
            pub uri: __il::Gc<crate::System::Uri>,
            pub proxy: __il::Gc<crate::System::Uri>,
            pub use_connect: bool,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New(uri: __il::Gc<crate::System::Uri>, proxy: __il::Gc<crate::System::Uri>, use_connect: bool);
            inst fn _ctor(uri: __il::Gc<crate::System::Uri>, proxy: __il::Gc<crate::System::Uri>, use_connect: bool) = ".ctor";
            inst fn get_UsesProxy() -> bool;
        }
    }
}
