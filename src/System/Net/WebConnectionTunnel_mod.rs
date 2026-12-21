use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+WebConnectionTunnel")]
cordl_type! {
    #[il2cpp("System.Net", "WebConnectionTunnel", feature = "System+Net+WebConnectionTunnel")]
    class WebConnectionTunnel: __il::Il2CppObject {
        fields {
            pub _Request_k__BackingField: __il::Gc<crate::System::Net::HttpWebRequest>,
            pub _ConnectUri_k__BackingField: __il::Gc<crate::System::Uri>,
            pub connectRequest: __il::Gc<crate::System::Net::HttpWebRequest>,
            pub ntlmAuthState: crate::System::Net::WebConnectionTunnel_NtlmAuthState,
            pub _Success_k__BackingField: bool,
            pub _CloseConnection_k__BackingField: bool,
            pub _StatusCode_k__BackingField: i32,
            pub _StatusDescription_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _Challenge_k__BackingField: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub _Headers_k__BackingField: __il::Gc<crate::System::Net::WebHeaderCollection>,
            pub _ProxyVersion_k__BackingField: __il::Gc<crate::System::Version>,
            pub _Data_k__BackingField: __il::Gc<__il::Il2CppArray<u8>>,
        }
        types {
            #[cfg(feature = "System+Net+WebConnectionTunnel+NtlmAuthState")]
            pub NtlmAuthState = crate::System::Net::WebConnectionTunnel_NtlmAuthState;
        }
        methods {
            inst fn FlushContents(stream: __il::Gc<crate::System::IO::Stream>, contentLength: i32);
            inst fn Initialize(stream: __il::Gc<crate::System::IO::Stream>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            ctor fn New(request: __il::Gc<crate::System::Net::HttpWebRequest>, connectUri: __il::Gc<crate::System::Uri>);
            inst fn ReadHeaders(stream: __il::Gc<crate::System::IO::Stream>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::System::ValueTuple_3<__il::Gc<crate::System::Net::WebHeaderCollection>, __il::Gc<__il::Il2CppArray<u8>>, i32>>>;
            inst fn _ctor(request: __il::Gc<crate::System::Net::HttpWebRequest>, connectUri: __il::Gc<crate::System::Uri>) = ".ctor";
            inst fn get_Challenge() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn get_CloseConnection() -> bool;
            inst fn get_ConnectUri() -> __il::Gc<crate::System::Uri>;
            inst fn get_Data() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn get_Headers() -> __il::Gc<crate::System::Net::WebHeaderCollection>;
            inst fn get_ProxyVersion() -> __il::Gc<crate::System::Version>;
            inst fn get_Request() -> __il::Gc<crate::System::Net::HttpWebRequest>;
            inst fn get_StatusCode() -> i32;
            inst fn get_Success() -> bool;
            inst fn set_Challenge(value: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>);
            inst fn set_CloseConnection(value: bool);
            inst fn set_Data(value: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn set_Headers(value: __il::Gc<crate::System::Net::WebHeaderCollection>);
            inst fn set_ProxyVersion(value: __il::Gc<crate::System::Version>);
            inst fn set_StatusCode(value: i32);
            inst fn set_StatusDescription(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Success(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_System+Net+WebConnectionTunnel+NtlmAuthState")]
cordl_type! {
    #[il2cpp("System.Net", "WebConnectionTunnel/NtlmAuthState")]
    enum WebConnectionTunnel_NtlmAuthState: i32 {
        Challenge = 1i32,
        None = 0i32,
        Response = 2i32,
    }
}
