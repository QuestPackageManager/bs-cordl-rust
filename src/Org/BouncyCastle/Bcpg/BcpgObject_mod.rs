use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+BcpgObject")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg", "BcpgObject", feature = "Org+BouncyCastle+Bcpg+BcpgObject")]
    class BcpgObject: __il::Il2CppObject, contract = BcpgObject_Methods {
        methods {
            abstract(5) fn Encode(bcpgOut: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgOutputStream>);
            virtual(4) fn GetEncoded() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
