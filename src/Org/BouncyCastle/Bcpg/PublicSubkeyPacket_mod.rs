use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+PublicSubkeyPacket")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg", "PublicSubkeyPacket", feature = "Org+BouncyCastle+Bcpg+PublicSubkeyPacket")]
    class PublicSubkeyPacket: crate::Org::BouncyCastle::Bcpg::PublicKeyPacket {
        methods {
            virtual(4) fn Encode(bcpgOut: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgOutputStream>);
            ctor fn New_BcpgInputStream0(bcpgIn: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>);
            ctor fn New_PublicKeyAlgorithmTag_DateTime_IBcpgKey1(algorithm: crate::Org::BouncyCastle::Bcpg::PublicKeyAlgorithmTag, _cordl_time: crate::System::DateTime, key: __il::Gc<crate::Org::BouncyCastle::Bcpg::IBcpgKey>);
            inst fn _ctor_BcpgInputStream0(bcpgIn: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>) = ".ctor";
            inst fn _ctor_PublicKeyAlgorithmTag_DateTime_IBcpgKey1(algorithm: crate::Org::BouncyCastle::Bcpg::PublicKeyAlgorithmTag, _cordl_time: crate::System::DateTime, key: __il::Gc<crate::Org::BouncyCastle::Bcpg::IBcpgKey>) = ".ctor";
        }
    }
}
