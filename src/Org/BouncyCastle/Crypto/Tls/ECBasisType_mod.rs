use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+ECBasisType")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "ECBasisType", feature = "Org+BouncyCastle+Crypto+Tls+ECBasisType")]
    class ECBasisType: __il::Il2CppObject, contract = ECBasisType_Methods {
        consts {
            ec_basis_pentanomial: u8 = 2u8;
            ec_basis_trinomial: u8 = 1u8;
        }
        methods {
            static fn IsValid(ecBasisType: u8) -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
