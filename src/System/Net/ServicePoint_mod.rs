use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+ServicePoint")]
cordl_type! {
    #[il2cpp("System.Net", "ServicePoint", feature = "System+Net+ServicePoint")]
    class ServicePoint: __il::Il2CppObject {
        fields {
            pub uri: __il::Gc<crate::System::Uri>,
            pub lastDnsResolve: crate::System::DateTime,
            pub protocolVersion: __il::Gc<crate::System::Version>,
            pub host: __il::Gc<crate::System::Net::IPHostEntry>,
            pub usesProxy: bool,
            pub sendContinue: bool,
            pub useConnect: bool,
            pub hostE: __il::Gc<__il::Il2CppObject>,
            pub useNagle: bool,
            pub endPointCallback: __il::Gc<crate::System::Net::BindIPEndPoint>,
            pub tcp_keepalive: bool,
            pub tcp_keepalive_time: i32,
            pub tcp_keepalive_interval: i32,
            pub disposed: bool,
            pub connectionLeaseTimeout: i32,
            pub receiveBufferSize: i32,
            pub _Key_k__BackingField: __il::Gc<crate::System::Net::ServicePointManager_SPKey>,
            pub _Scheduler_k__BackingField: __il::Gc<crate::System::Net::ServicePointScheduler>,
            pub connectionLimit: i32,
            pub maxIdleTime: i32,
            pub m_ServerCertificateOrBytes: __il::Gc<__il::Il2CppObject>,
            pub m_ClientCertificateOrBytes: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn CallEndPointDelegate(sock: __il::Gc<crate::System::Net::Sockets::Socket>, remote: __il::Gc<crate::System::Net::IPEndPoint>) -> bool;
            inst fn CloseConnectionGroup(connectionGroupName: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn FreeServicePoint();
            inst fn KeepAliveSetup(socket: __il::Gc<crate::System::Net::Sockets::Socket>);
            ctor fn New(key: __il::Gc<crate::System::Net::ServicePointManager_SPKey>, uri: __il::Gc<crate::System::Uri>, connectionLimit: i32, maxIdleTime: i32);
            static fn PutBytes(bytes: __il::Gc<__il::Il2CppArray<u8>>, v: u32, offset: i32);
            inst fn SendRequest(operation: __il::Gc<crate::System::Net::WebOperation>, groupName: __il::Gc<__il::Il2CppString>);
            inst fn SetTcpKeepAlive(enabled: bool, keepAliveTime: i32, keepAliveInterval: i32);
            inst fn SetVersion(version: __il::Gc<crate::System::Version>);
            inst fn UpdateClientCertificate(certificate: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate>);
            inst fn UpdateServerCertificate(certificate: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate>);
            inst fn _ctor(key: __il::Gc<crate::System::Net::ServicePointManager_SPKey>, uri: __il::Gc<crate::System::Uri>, connectionLimit: i32, maxIdleTime: i32) = ".ctor";
            inst fn get_Address() -> __il::Gc<crate::System::Uri>;
            inst fn get_ConnectionLimit() -> i32;
            inst fn get_HasTimedOut() -> bool;
            inst fn get_HostEntry() -> __il::Gc<crate::System::Net::IPHostEntry>;
            inst fn get_Key() -> __il::Gc<crate::System::Net::ServicePointManager_SPKey>;
            virtual(4) fn get_ProtocolVersion() -> __il::Gc<crate::System::Version>;
            inst fn get_Scheduler() -> __il::Gc<crate::System::Net::ServicePointScheduler>;
            inst fn get_SendContinue() -> bool;
            inst fn get_UseConnect() -> bool;
            inst fn get_UseNagleAlgorithm() -> bool;
            inst fn get_UsesProxy() -> bool;
            inst fn set_BindIPEndPointDelegate(value: __il::Gc<crate::System::Net::BindIPEndPoint>);
            inst fn set_Expect100Continue(value: bool);
            inst fn set_Scheduler(value: __il::Gc<crate::System::Net::ServicePointScheduler>);
            inst fn set_SendContinue(value: bool);
            inst fn set_UseConnect(value: bool);
            inst fn set_UseNagleAlgorithm(value: bool);
            inst fn set_UsesProxy(value: bool);
        }
    }
}
