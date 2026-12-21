use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+WebProxy")]
cordl_type! {
    #[il2cpp("System.Net", "WebProxy", feature = "System+Net+WebProxy")]
    class WebProxy: __il::Il2CppObject {
        implements {
            crate::System::Net::IWebProxy,
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub _UseRegistry: bool,
            pub _BypassOnLocal: bool,
            pub m_EnableAutoproxy: bool,
            pub _ProxyAddress: __il::Gc<crate::System::Uri>,
            pub _BypassList: __il::Gc<crate::System::Collections::ArrayList>,
            pub _Credentials: __il::Gc<crate::System::Net::ICredentials>,
            pub _RegExBypassList: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Text::RegularExpressions::Regex>>>,
            pub _ProxyHostAddresses: __il::Gc<crate::System::Collections::Hashtable>,
            pub m_ScriptEngine: __il::Gc<crate::System::Net::AutoWebProxyScriptEngine>,
        }
        methods {
            static fn AreAllBypassed(proxies: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>, checkFirstOnly: bool) -> bool;
            static fn CreateDefaultProxy() -> __il::Gc<crate::System::Net::IWebProxy>;
            virtual(8) fn GetObjectData(serializationInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, streamingContext: crate::System::Runtime::Serialization::StreamingContext);
            inst fn GetProxy(destination: __il::Gc<crate::System::Uri>) -> __il::Gc<crate::System::Uri>;
            inst fn GetProxyAuto(destination: __il::Gc<crate::System::Uri>, proxyUri: __il::ByRefMut<__il::Gc<crate::System::Uri>>) -> bool;
            inst fn IsBypassed(host: __il::Gc<crate::System::Uri>) -> bool;
            inst fn IsBypassedAuto(destination: __il::Gc<crate::System::Uri>, isBypassed: __il::ByRefMut<bool>) -> bool;
            inst fn IsBypassedManual(host: __il::Gc<crate::System::Uri>) -> bool;
            inst fn IsLocal(host: __il::Gc<crate::System::Uri>) -> bool;
            inst fn IsLocalInProxyHash(host: __il::Gc<crate::System::Uri>) -> bool;
            inst fn IsMatchInBypassList(input: __il::Gc<crate::System::Uri>) -> bool;
            ctor fn New_0();
            ctor fn New_SerializationInfo_StreamingContext2(serializationInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, streamingContext: crate::System::Runtime::Serialization::StreamingContext);
            ctor fn New_Uri__cordl_bool_Il2CppArray_ICredentials1(Address: __il::Gc<crate::System::Uri>, BypassOnLocal: bool, BypassList: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, Credentials: __il::Gc<crate::System::Net::ICredentials>);
            ctor fn New__cordl_bool3(enableAutoproxy: bool);
            static fn ProxyUri(proxyName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Uri>;
            inst fn System_Runtime_Serialization_ISerializable_GetObjectData(serializationInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, streamingContext: crate::System::Runtime::Serialization::StreamingContext) = "System.Runtime.Serialization.ISerializable.GetObjectData";
            inst fn UnsafeUpdateFromRegistry();
            inst fn UpdateRegExList(canThrow: bool);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext2(serializationInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, streamingContext: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn _ctor_Uri__cordl_bool_Il2CppArray_ICredentials1(Address: __il::Gc<crate::System::Uri>, BypassOnLocal: bool, BypassList: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, Credentials: __il::Gc<crate::System::Net::ICredentials>) = ".ctor";
            inst fn _ctor__cordl_bool3(enableAutoproxy: bool) = ".ctor";
            inst fn get_Credentials() -> __il::Gc<crate::System::Net::ICredentials>;
            inst fn get_ScriptEngine() -> __il::Gc<crate::System::Net::AutoWebProxyScriptEngine>;
            inst fn get_UseDefaultCredentials() -> bool;
            inst fn set_UseDefaultCredentials(value: bool);
        }
    }
}
