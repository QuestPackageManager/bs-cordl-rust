use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+DsaKeyParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "DsaKeyParameters", feature = "Org+BouncyCastle+Crypto+Parameters+DsaKeyParameters")]
    class DsaKeyParameters: crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter, contract = DsaKeyParameters_Methods {
        fields {
            pub parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DsaParameters>,
        }
        methods {
            inst fn Equals_DsaKeyParameters1(other: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DsaKeyParameters>) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New(isPrivate: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DsaParameters>);
            inst fn _ctor(isPrivate: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DsaParameters>) = ".ctor";
            inst fn get_Parameters() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DsaParameters>;
        }
    }
}
