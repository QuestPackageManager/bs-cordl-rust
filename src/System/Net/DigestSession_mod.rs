use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+DigestSession")]
cordl_type! {
    #[il2cpp("System.Net", "DigestSession", feature = "System+Net+DigestSession")]
    class DigestSession: __il::Il2CppObject {
        fields {
            pub lastUse: crate::System::DateTime,
            pub _nc: i32,
            pub hash: __il::Gc<crate::System::Security::Cryptography::HashAlgorithm>,
            pub parser: __il::Gc<crate::System::Net::DigestHeaderParser>,
            pub _cnonce: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn Authenticate(webRequest: __il::Gc<crate::System::Net::WebRequest>, credentials: __il::Gc<crate::System::Net::ICredentials>) -> __il::Gc<crate::System::Net::Authorization>;
            inst fn HA1(username: __il::Gc<__il::Il2CppString>, password: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn HA2(webRequest: __il::Gc<crate::System::Net::HttpWebRequest>) -> __il::Gc<__il::Il2CppString>;
            inst fn HashToHexString(toBeHashed: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            ctor fn New();
            inst fn Parse(challenge: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn Response(username: __il::Gc<__il::Il2CppString>, password: __il::Gc<__il::Il2CppString>, webRequest: __il::Gc<crate::System::Net::HttpWebRequest>) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
            inst fn get_Algorithm() -> __il::Gc<__il::Il2CppString>;
            inst fn get_CNonce() -> __il::Gc<__il::Il2CppString>;
            inst fn get_LastUse() -> crate::System::DateTime;
            inst fn get_Nonce() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Opaque() -> __il::Gc<__il::Il2CppString>;
            inst fn get_QOP() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Realm() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
