use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+RSACryptoServiceProvider")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "RSACryptoServiceProvider", feature = "System+Security+Cryptography+RSACryptoServiceProvider")]
    class RSACryptoServiceProvider: crate::System::Security::Cryptography::RSA {
        fields {
            pub store: __il::Gc<crate::Mono::Security::Cryptography::KeyPairPersistence>,
            pub persistKey: bool,
            pub persisted: bool,
            pub privateKeyExportable: bool,
            pub m_disposed: bool,
            pub rsa: __il::Gc<crate::Mono::Security::Cryptography::RSAManaged>,
        }
        methods {
            inst fn Common_CspParameters1(p: __il::Gc<crate::System::Security::Cryptography::CspParameters>) = "Common";
            inst fn Common_i32__cordl_bool0(dwKeySize: i32, parameters: bool) = "Common";
            virtual(5) fn Dispose(disposing: bool);
            virtual(10) fn EncryptValue(rgb: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(11) fn ExportParameters(includePrivateParameters: bool) -> crate::System::Security::Cryptography::RSAParameters;
            virtual(1) fn Finalize();
            inst fn GetHashNameFromOID(oid: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            virtual(12) fn ImportParameters(parameters: crate::System::Security::Cryptography::RSAParameters);
            ctor fn New_0();
            ctor fn New_CspParameters1(parameters: __il::Gc<crate::System::Security::Cryptography::CspParameters>);
            ctor fn New_i32_2(dwKeySize: i32);
            ctor fn New_i32_CspParameters3(dwKeySize: i32, parameters: __il::Gc<crate::System::Security::Cryptography::CspParameters>);
            inst fn OnKeyGenerated(sender: __il::Gc<__il::Il2CppObject>, e: __il::Gc<crate::System::EventArgs>);
            inst fn VerifyHash(rgbHash: __il::Gc<__il::Il2CppArray<u8>>, str: __il::Gc<__il::Il2CppString>, rgbSignature: __il::Gc<__il::Il2CppArray<u8>>) -> bool;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_CspParameters1(parameters: __il::Gc<crate::System::Security::Cryptography::CspParameters>) = ".ctor";
            inst fn _ctor_i32_2(dwKeySize: i32) = ".ctor";
            inst fn _ctor_i32_CspParameters3(dwKeySize: i32, parameters: __il::Gc<crate::System::Security::Cryptography::CspParameters>) = ".ctor";
            virtual(6) fn get_KeySize() -> i32;
            inst fn get_PublicOnly() -> bool;
            static fn get_UseMachineKeyStore() -> bool;
        }
    }
}
