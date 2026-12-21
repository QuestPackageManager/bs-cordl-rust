use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Utilities+Zlib+Adler32")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Utilities.Zlib", "Adler32", feature = "Org+BouncyCastle+Utilities+Zlib+Adler32")]
    class Adler32: __il::Il2CppObject {
        consts {
            BASE: i32 = 65521i32;
            NMAX: i32 = 5552i32;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn adler32(adler: i64, buf: __il::Gc<__il::Il2CppArray<u8>>, index: i32, len: i32) -> i64;
        }
    }
}
