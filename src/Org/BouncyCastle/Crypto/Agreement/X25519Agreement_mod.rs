use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Agreement+X25519Agreement")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Agreement", "X25519Agreement", feature = "Org+BouncyCastle+Crypto+Agreement+X25519Agreement")]
    class X25519Agreement: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IRawAgreement,
        }
        fields {
            pub privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::X25519PrivateKeyParameters>,
        }
        methods {
            inst fn CalculateAgreement(publicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>, buf: __il::Gc<__il::Il2CppArray<u8>>, off: i32);
            inst fn Init(parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_AgreementSize() -> i32;
        }
    }
}
