use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+OpenPgp+PgpLiteralDataGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg.OpenPgp", "PgpLiteralDataGenerator", feature = "Org+BouncyCastle+Bcpg+OpenPgp+PgpLiteralDataGenerator")]
    class PgpLiteralDataGenerator: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Bcpg::OpenPgp::IStreamGenerator,
        }
        fields {
            pub pkOut: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgOutputStream>,
            pub oldFormat: bool,
        }
        consts {
            Binary: __il::Il2CppChar = __il::Il2CppChar('b' as u16);
            Console: &'static str = "_CONSOLE";
            Text: __il::Il2CppChar = __il::Il2CppChar('t' as u16);
            Utf8: __il::Il2CppChar = __il::Il2CppChar('u' as u16);
        }
        methods {
            inst fn Close();
            ctor fn New_0();
            ctor fn New__cordl_bool1(oldFormat: bool);
            inst fn Open_FileInfo2(outStr: __il::Gc<crate::System::IO::Stream>, format: __il::Il2CppChar, file: __il::Gc<crate::System::IO::FileInfo>) -> __il::Gc<crate::System::IO::Stream> = "Open";
            inst fn Open_Il2CppString_DateTime_Il2CppArray1(outStr: __il::Gc<crate::System::IO::Stream>, format: __il::Il2CppChar, name: __il::Gc<__il::Il2CppString>, modificationTime: crate::System::DateTime, buffer: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::System::IO::Stream> = "Open";
            inst fn Open_Il2CppString_i64_DateTime0(outStr: __il::Gc<crate::System::IO::Stream>, format: __il::Il2CppChar, name: __il::Gc<__il::Il2CppString>, length: i64, modificationTime: crate::System::DateTime) -> __il::Gc<crate::System::IO::Stream> = "Open";
            inst fn WriteHeader(outStr: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgOutputStream>, format: __il::Il2CppChar, encName: __il::Gc<__il::Il2CppArray<u8>>, modificationTime: i64);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor__cordl_bool1(oldFormat: bool) = ".ctor";
        }
    }
}
