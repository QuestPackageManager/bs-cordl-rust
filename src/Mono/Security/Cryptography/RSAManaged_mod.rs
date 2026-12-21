use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Security+Cryptography+RSAManaged")]
cordl_type! {
    #[il2cpp("Mono.Security.Cryptography", "RSAManaged", feature = "Mono+Security+Cryptography+RSAManaged")]
    class RSAManaged: crate::System::Security::Cryptography::RSA {
        fields {
            pub isCRTpossible: bool,
            pub keyBlinding: bool,
            pub keypairGenerated: bool,
            pub m_disposed: bool,
            pub d: __il::Gc<crate::Mono::Math::BigInteger>,
            pub p: __il::Gc<crate::Mono::Math::BigInteger>,
            pub q: __il::Gc<crate::Mono::Math::BigInteger>,
            pub dp: __il::Gc<crate::Mono::Math::BigInteger>,
            pub dq: __il::Gc<crate::Mono::Math::BigInteger>,
            pub qInv: __il::Gc<crate::Mono::Math::BigInteger>,
            pub n: __il::Gc<crate::Mono::Math::BigInteger>,
            pub e: __il::Gc<crate::Mono::Math::BigInteger>,
            pub KeyGenerated: __il::Gc<crate::Mono::Security::Cryptography::RSAManaged_KeyGeneratedEventHandler>,
        }
        types {
            #[cfg(feature = "Mono+Security+Cryptography+RSAManaged+KeyGeneratedEventHandler")]
            pub KeyGeneratedEventHandler = crate::Mono::Security::Cryptography::RSAManaged_KeyGeneratedEventHandler;
        }
        methods {
            virtual(5) fn Dispose(disposing: bool);
            virtual(10) fn EncryptValue(rgb: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(11) fn ExportParameters(includePrivateParameters: bool) -> crate::System::Security::Cryptography::RSAParameters;
            virtual(1) fn Finalize();
            inst fn GenerateKeyPair();
            inst fn GetPaddedValue(value: __il::Gc<crate::Mono::Math::BigInteger>, length: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(12) fn ImportParameters(parameters: crate::System::Security::Cryptography::RSAParameters);
            ctor fn New(keySize: i32);
            virtual(9) fn ToXmlString(includePrivateParameters: bool) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(keySize: i32) = ".ctor";
            inst fn add_KeyGenerated(value: __il::Gc<crate::Mono::Security::Cryptography::RSAManaged_KeyGeneratedEventHandler>);
            virtual(6) fn get_KeySize() -> i32;
            inst fn get_PublicOnly() -> bool;
            inst fn remove_KeyGenerated(value: __il::Gc<crate::Mono::Security::Cryptography::RSAManaged_KeyGeneratedEventHandler>);
        }
    }
}
#[cfg(feature = "cordl_class_Mono+Security+Cryptography+RSAManaged+KeyGeneratedEventHandler")]
cordl_type! {
    #[il2cpp("Mono.Security.Cryptography", "RSAManaged/KeyGeneratedEventHandler", feature = "Mono+Security+Cryptography+RSAManaged+KeyGeneratedEventHandler")]
    class RSAManaged_KeyGeneratedEventHandler: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(sender: __il::Gc<__il::Il2CppObject>, e: __il::Gc<crate::System::EventArgs>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
