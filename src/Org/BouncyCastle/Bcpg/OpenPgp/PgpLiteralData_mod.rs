use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+OpenPgp+PgpLiteralData")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg.OpenPgp", "PgpLiteralData", feature = "Org+BouncyCastle+Bcpg+OpenPgp+PgpLiteralData")]
    class PgpLiteralData: crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpObject {
        fields {
            pub data: __il::Gc<crate::Org::BouncyCastle::Bcpg::LiteralDataPacket>,
        }
        consts {
            Binary: char = 'b';
            Console: &'static str = "_CONSOLE";
            Text: char = 't';
            Utf8: char = 'u';
        }
        methods {
            inst fn GetDataStream() -> __il::Gc<crate::System::IO::Stream>;
            inst fn GetInputStream() -> __il::Gc<crate::System::IO::Stream>;
            inst fn GetRawFileName() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New(bcpgInput: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>);
            inst fn _ctor(bcpgInput: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>) = ".ctor";
            inst fn get_FileName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Format() -> i32;
            inst fn get_ModificationTime() -> crate::System::DateTime;
        }
    }
}
