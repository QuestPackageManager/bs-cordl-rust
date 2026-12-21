use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Operators+DefaultSignatureCalculator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Operators", "DefaultSignatureCalculator", feature = "Org+BouncyCastle+Crypto+Operators+DefaultSignatureCalculator")]
    class DefaultSignatureCalculator: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IStreamCalculator,
        }
        fields {
            pub mSignerSink: __il::Gc<crate::Org::BouncyCastle::Crypto::IO::SignerSink>,
        }
        methods {
            inst fn GetResult() -> __il::Gc<__il::Il2CppObject>;
            ctor fn New(signer: __il::Gc<crate::Org::BouncyCastle::Crypto::ISigner>);
            inst fn _ctor(signer: __il::Gc<crate::Org::BouncyCastle::Crypto::ISigner>) = ".ctor";
            inst fn get_Stream() -> __il::Gc<crate::System::IO::Stream>;
        }
    }
}
