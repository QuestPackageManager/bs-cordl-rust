use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+OutputStreamPacket")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg", "OutputStreamPacket", feature = "Org+BouncyCastle+Bcpg+OutputStreamPacket")]
    class OutputStreamPacket: __il::Il2CppObject, contract = OutputStreamPacket_Methods {
        fields {
            pub bcpgOut: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgOutputStream>,
        }
        methods {
            abstract(5) fn Close();
            ctor fn New(bcpgOut: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgOutputStream>);
            abstract(4) fn Open() -> __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgOutputStream>;
            inst fn _ctor(bcpgOut: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgOutputStream>) = ".ctor";
        }
    }
}
