use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+DSACryptoServiceProvider")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "DSACryptoServiceProvider", feature = "System+Security+Cryptography+DSACryptoServiceProvider")]
    class DSACryptoServiceProvider: crate::System::Security::Cryptography::DSA {
        fields {
            pub store: __il::Gc<crate::Mono::Security::Cryptography::KeyPairPersistence>,
            pub persistKey: bool,
            pub persisted: bool,
            pub privateKeyExportable: bool,
            pub m_disposed: bool,
            pub dsa: __il::Gc<crate::Mono::Security::Cryptography::DSAManaged>,
        }
        methods {
            inst fn Common(dwKeySize: i32, parameters: bool);
            virtual(5) fn Dispose(disposing: bool);
            virtual(11) fn ExportParameters(includePrivateParameters: bool) -> crate::System::Security::Cryptography::DSAParameters;
            virtual(1) fn Finalize();
            virtual(12) fn ImportParameters(parameters: crate::System::Security::Cryptography::DSAParameters);
            ctor fn New_0();
            ctor fn New_i32_1(dwKeySize: i32);
            inst fn OnKeyGenerated(sender: __il::Gc<__il::Il2CppObject>, e: __il::Gc<crate::System::EventArgs>);
            virtual(10) fn VerifySignature(rgbHash: __il::Gc<__il::Il2CppArray<u8>>, rgbSignature: __il::Gc<__il::Il2CppArray<u8>>) -> bool;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_i32_1(dwKeySize: i32) = ".ctor";
            virtual(6) fn get_KeySize() -> i32;
            inst fn get_PublicOnly() -> bool;
        }
    }
}
