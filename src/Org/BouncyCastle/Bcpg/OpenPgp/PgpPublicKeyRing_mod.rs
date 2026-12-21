use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+OpenPgp+PgpPublicKeyRing")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg.OpenPgp", "PgpPublicKeyRing", feature = "Org+BouncyCastle+Bcpg+OpenPgp+PgpPublicKeyRing")]
    class PgpPublicKeyRing: crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpKeyRing {
        fields {
            pub keys: __il::Gc<crate::System::Collections::IList>,
        }
        methods {
            virtual(8) fn Encode(outStr: __il::Gc<crate::System::IO::Stream>);
            virtual(7) fn GetEncoded() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(4) fn GetPublicKey_0() -> __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPublicKey> = "GetPublicKey";
            virtual(5) fn GetPublicKey_i64_1(keyId: i64) -> __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPublicKey> = "GetPublicKey";
            virtual(6) fn GetPublicKeys() -> __il::Gc<crate::System::Collections::IEnumerable>;
            static fn InsertPublicKey(pubRing: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPublicKeyRing>, pubKey: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPublicKey>) -> __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPublicKeyRing>;
            ctor fn New_IList1(pubKeys: __il::Gc<crate::System::Collections::IList>);
            ctor fn New_Il2CppArray0(encoding: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_Stream2(inputStream: __il::Gc<crate::System::IO::Stream>);
            static fn ReadPublicKeyPacket(bcpgInput: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>) -> __il::Gc<crate::Org::BouncyCastle::Bcpg::PublicKeyPacket>;
            static fn ReadSubkey(bcpgInput: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>) -> __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPublicKey>;
            static fn RemovePublicKey(pubRing: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPublicKeyRing>, pubKey: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPublicKey>) -> __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPublicKeyRing>;
            inst fn _ctor_IList1(pubKeys: __il::Gc<crate::System::Collections::IList>) = ".ctor";
            inst fn _ctor_Il2CppArray0(encoding: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_Stream2(inputStream: __il::Gc<crate::System::IO::Stream>) = ".ctor";
        }
    }
}
