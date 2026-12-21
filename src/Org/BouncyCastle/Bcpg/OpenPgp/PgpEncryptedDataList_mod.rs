use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+OpenPgp+PgpEncryptedDataList")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg.OpenPgp", "PgpEncryptedDataList", feature = "Org+BouncyCastle+Bcpg+OpenPgp+PgpEncryptedDataList")]
    class PgpEncryptedDataList: crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpObject {
        fields {
            pub list: __il::Gc<crate::System::Collections::IList>,
            pub data: __il::Gc<crate::Org::BouncyCastle::Bcpg::InputStreamPacket>,
        }
        methods {
            inst fn Get(index: i32) -> __il::Gc<__il::Il2CppObject>;
            inst fn GetEncryptedDataObjects() -> __il::Gc<crate::System::Collections::IEnumerable>;
            ctor fn New(bcpgInput: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>);
            inst fn _ctor(bcpgInput: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_IsEmpty() -> bool;
            inst fn get_Item(index: i32) -> __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpEncryptedData>;
            inst fn get_Size() -> i32;
        }
    }
}
