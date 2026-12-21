use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+PublicKeyPacket")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg", "PublicKeyPacket", feature = "Org+BouncyCastle+Bcpg+PublicKeyPacket")]
    class PublicKeyPacket: crate::Org::BouncyCastle::Bcpg::ContainedPacket {
        fields {
            pub version: i32,
            pub _cordl_time: i64,
            pub validDays: i32,
            pub algorithm: crate::Org::BouncyCastle::Bcpg::PublicKeyAlgorithmTag,
            pub key: __il::Gc<crate::Org::BouncyCastle::Bcpg::IBcpgKey>,
        }
        methods {
            virtual(4) fn Encode(bcpgOut: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgOutputStream>);
            virtual(10) fn GetEncodedContents() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(8) fn GetTime() -> crate::System::DateTime;
            ctor fn New_BcpgInputStream0(bcpgIn: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>);
            ctor fn New_PublicKeyAlgorithmTag_DateTime_IBcpgKey1(algorithm: crate::Org::BouncyCastle::Bcpg::PublicKeyAlgorithmTag, _cordl_time: crate::System::DateTime, key: __il::Gc<crate::Org::BouncyCastle::Bcpg::IBcpgKey>);
            inst fn _ctor_BcpgInputStream0(bcpgIn: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>) = ".ctor";
            inst fn _ctor_PublicKeyAlgorithmTag_DateTime_IBcpgKey1(algorithm: crate::Org::BouncyCastle::Bcpg::PublicKeyAlgorithmTag, _cordl_time: crate::System::DateTime, key: __il::Gc<crate::Org::BouncyCastle::Bcpg::IBcpgKey>) = ".ctor";
            virtual(6) fn get_Algorithm() -> crate::Org::BouncyCastle::Bcpg::PublicKeyAlgorithmTag;
            virtual(9) fn get_Key() -> __il::Gc<crate::Org::BouncyCastle::Bcpg::IBcpgKey>;
            virtual(7) fn get_ValidDays() -> i32;
            virtual(5) fn get_Version() -> i32;
        }
    }
}
