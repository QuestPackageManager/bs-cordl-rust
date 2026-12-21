use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+OpenPgp+PgpCompressedData")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg.OpenPgp", "PgpCompressedData", feature = "Org+BouncyCastle+Bcpg+OpenPgp+PgpCompressedData")]
    class PgpCompressedData: crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpObject {
        fields {
            pub data: __il::Gc<crate::Org::BouncyCastle::Bcpg::CompressedDataPacket>,
        }
        methods {
            inst fn GetDataStream() -> __il::Gc<crate::System::IO::Stream>;
            inst fn GetInputStream() -> __il::Gc<crate::System::IO::Stream>;
            ctor fn New(bcpgInput: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>);
            inst fn _ctor(bcpgInput: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>) = ".ctor";
            inst fn get_Algorithm() -> crate::Org::BouncyCastle::Bcpg::CompressionAlgorithmTag;
        }
    }
}
