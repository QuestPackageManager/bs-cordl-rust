use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+MarkerPacket")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg", "MarkerPacket", feature = "Org+BouncyCastle+Bcpg+MarkerPacket")]
    class MarkerPacket: crate::Org::BouncyCastle::Bcpg::ContainedPacket {
        fields {
            pub marker: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            virtual(4) fn Encode(bcpgOut: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgOutputStream>);
            ctor fn New(bcpgIn: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>);
            inst fn _ctor(bcpgIn: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>) = ".ctor";
        }
    }
}
