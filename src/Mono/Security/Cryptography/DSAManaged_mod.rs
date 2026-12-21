use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Security+Cryptography+DSAManaged")]
cordl_type! {
    #[il2cpp("Mono.Security.Cryptography", "DSAManaged", feature = "Mono+Security+Cryptography+DSAManaged")]
    class DSAManaged: crate::System::Security::Cryptography::DSA {
        fields {
            pub keypairGenerated: bool,
            pub m_disposed: bool,
            pub p: __il::Gc<crate::Mono::Math::BigInteger>,
            pub q: __il::Gc<crate::Mono::Math::BigInteger>,
            pub g: __il::Gc<crate::Mono::Math::BigInteger>,
            pub x: __il::Gc<crate::Mono::Math::BigInteger>,
            pub y: __il::Gc<crate::Mono::Math::BigInteger>,
            pub j: __il::Gc<crate::Mono::Math::BigInteger>,
            pub seed: __il::Gc<crate::Mono::Math::BigInteger>,
            pub counter: i32,
            pub j_missing: bool,
            pub rng: __il::Gc<crate::System::Security::Cryptography::RandomNumberGenerator>,
            pub KeyGenerated: __il::Gc<crate::Mono::Security::Cryptography::DSAManaged_KeyGeneratedEventHandler>,
        }
        types {
            #[cfg(feature = "Mono+Security+Cryptography+DSAManaged+KeyGeneratedEventHandler")]
            pub KeyGeneratedEventHandler = crate::Mono::Security::Cryptography::DSAManaged_KeyGeneratedEventHandler;
        }
        methods {
            virtual(5) fn Dispose(disposing: bool);
            virtual(11) fn ExportParameters(includePrivateParameters: bool) -> crate::System::Security::Cryptography::DSAParameters;
            virtual(1) fn Finalize();
            inst fn Generate();
            inst fn GenerateKeyPair();
            inst fn GenerateParams(keyLength: i32);
            virtual(12) fn ImportParameters(parameters: crate::System::Security::Cryptography::DSAParameters);
            ctor fn New(dwKeySize: i32);
            inst fn NormalizeArray(array: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(10) fn VerifySignature(rgbHash: __il::Gc<__il::Il2CppArray<u8>>, rgbSignature: __il::Gc<__il::Il2CppArray<u8>>) -> bool;
            inst fn _ctor(dwKeySize: i32) = ".ctor";
            inst fn add(a: __il::Gc<__il::Il2CppArray<u8>>, b: __il::Gc<__il::Il2CppArray<u8>>, value: i32);
            inst fn add_KeyGenerated(value: __il::Gc<crate::Mono::Security::Cryptography::DSAManaged_KeyGeneratedEventHandler>);
            virtual(6) fn get_KeySize() -> i32;
            inst fn get_PublicOnly() -> bool;
            inst fn get_Random() -> __il::Gc<crate::System::Security::Cryptography::RandomNumberGenerator>;
            inst fn remove_KeyGenerated(value: __il::Gc<crate::Mono::Security::Cryptography::DSAManaged_KeyGeneratedEventHandler>);
        }
    }
}
#[cfg(feature = "cordl_class_Mono+Security+Cryptography+DSAManaged+KeyGeneratedEventHandler")]
cordl_type! {
    #[il2cpp("Mono.Security.Cryptography", "DSAManaged/KeyGeneratedEventHandler", feature = "Mono+Security+Cryptography+DSAManaged+KeyGeneratedEventHandler")]
    class DSAManaged_KeyGeneratedEventHandler: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(sender: __il::Gc<__il::Il2CppObject>, e: __il::Gc<crate::System::EventArgs>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
