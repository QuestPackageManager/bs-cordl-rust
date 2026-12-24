use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+AsymmetricKeyParameter")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto", "AsymmetricKeyParameter", feature = "Org+BouncyCastle+Crypto+AsymmetricKeyParameter")]
    class AsymmetricKeyParameter: __il::Il2CppObject, contract = AsymmetricKeyParameter_Methods {
        implements {
            crate::Org::BouncyCastle::Crypto::ICipherParameters,
        }
        fields {
            pub privateKey: bool,
        }
        methods {
            inst fn Equals_AsymmetricKeyParameter1(other: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New(privateKey: bool);
            inst fn _ctor(privateKey: bool) = ".ctor";
            inst fn get_IsPrivate() -> bool;
        }
    }
}
