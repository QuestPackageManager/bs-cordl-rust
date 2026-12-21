use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+DigitallySigned")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "DigitallySigned", feature = "Org+BouncyCastle+Crypto+Tls+DigitallySigned")]
    class DigitallySigned: __il::Il2CppObject {
        fields {
            pub mAlgorithm: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::SignatureAndHashAlgorithm>,
            pub mSignature: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            virtual(6) fn Encode(output: __il::Gc<crate::System::IO::Stream>);
            ctor fn New(algorithm: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::SignatureAndHashAlgorithm>, signature: __il::Gc<__il::Il2CppArray<u8>>);
            static fn Parse(context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>, input: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DigitallySigned>;
            inst fn _ctor(algorithm: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::SignatureAndHashAlgorithm>, signature: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            virtual(4) fn get_Algorithm() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::SignatureAndHashAlgorithm>;
            virtual(5) fn get_Signature() -> __il::Gc<__il::Il2CppArray<u8>>;
        }
    }
}
