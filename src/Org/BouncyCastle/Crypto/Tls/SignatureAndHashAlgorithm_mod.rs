use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+SignatureAndHashAlgorithm")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "SignatureAndHashAlgorithm", feature = "Org+BouncyCastle+Crypto+Tls+SignatureAndHashAlgorithm")]
    class SignatureAndHashAlgorithm: __il::Il2CppObject {
        fields {
            pub mHash: u8,
            pub mSignature: u8,
        }
        methods {
            virtual(6) fn Encode(output: __il::Gc<crate::System::IO::Stream>);
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New(hash: u8, signature: u8);
            static fn Parse(input: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::SignatureAndHashAlgorithm>;
            inst fn _ctor(hash: u8, signature: u8) = ".ctor";
            virtual(4) fn get_Hash() -> u8;
            virtual(5) fn get_Signature() -> u8;
        }
    }
}
