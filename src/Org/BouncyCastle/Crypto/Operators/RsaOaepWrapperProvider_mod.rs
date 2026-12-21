use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Operators+RsaOaepWrapperProvider")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Operators", "RsaOaepWrapperProvider", feature = "Org+BouncyCastle+Crypto+Operators+RsaOaepWrapperProvider")]
    class RsaOaepWrapperProvider: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::Operators::WrapperProvider,
        }
        fields {
            pub digestOid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
        }
        methods {
            ctor fn New(digestOid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>);
            inst fn Org_BouncyCastle_Crypto_Operators_WrapperProvider_CreateWrapper(forWrapping: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>) -> __il::Gc<__il::Il2CppObject> = "Org.BouncyCastle.Crypto.Operators.WrapperProvider.CreateWrapper";
            inst fn _ctor(digestOid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) = ".ctor";
        }
    }
}
