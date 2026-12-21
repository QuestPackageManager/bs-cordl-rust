use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+CompressedDataPacket")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg", "CompressedDataPacket", feature = "Org+BouncyCastle+Bcpg+CompressedDataPacket")]
    class CompressedDataPacket: crate::Org::BouncyCastle::Bcpg::InputStreamPacket {
        fields {
            pub algorithm: crate::Org::BouncyCastle::Bcpg::CompressionAlgorithmTag,
        }
        methods {
            ctor fn New(bcpgIn: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>);
            inst fn _ctor(bcpgIn: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>) = ".ctor";
            inst fn get_Algorithm() -> crate::Org::BouncyCastle::Bcpg::CompressionAlgorithmTag;
        }
    }
}
