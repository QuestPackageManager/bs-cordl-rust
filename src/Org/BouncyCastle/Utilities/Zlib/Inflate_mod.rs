use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Utilities+Zlib+Inflate")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Utilities.Zlib", "Inflate", feature = "Org+BouncyCastle+Utilities+Zlib+Inflate")]
    class Inflate: __il::Il2CppObject {
        fields {
            pub mode: i32,
            pub method: i32,
            pub was: __il::Gc<__il::Il2CppArray<i64>>,
            pub need: i64,
            pub marker: i32,
            pub nowrap: i32,
            pub wbits: i32,
            pub blocks: __il::Gc<crate::Org::BouncyCastle::Utilities::Zlib::InfBlocks>,
        }
        consts {
            BAD: i32 = 13i32;
            BLOCKS: i32 = 7i32;
            CHECK1: i32 = 11i32;
            CHECK2: i32 = 10i32;
            CHECK3: i32 = 9i32;
            CHECK4: i32 = 8i32;
            DICT0: i32 = 6i32;
            DICT1: i32 = 5i32;
            DICT2: i32 = 4i32;
            DICT3: i32 = 3i32;
            DICT4: i32 = 2i32;
            DONE: i32 = 12i32;
            FLAG: i32 = 1i32;
            MAX_WBITS: i32 = 15i32;
            METHOD: i32 = 0i32;
            PRESET_DICT: i32 = 32i32;
            Z_BUF_ERROR: i32 = -5i32;
            Z_DATA_ERROR: i32 = -3i32;
            Z_DEFLATED: i32 = 8i32;
            Z_ERRNO: i32 = -1i32;
            Z_FINISH: i32 = 4i32;
            Z_FULL_FLUSH: i32 = 3i32;
            Z_MEM_ERROR: i32 = -4i32;
            Z_NEED_DICT: i32 = 2i32;
            Z_NO_FLUSH: i32 = 0i32;
            Z_OK: i32 = 0i32;
            Z_PARTIAL_FLUSH: i32 = 1i32;
            Z_STREAM_END: i32 = 1i32;
            Z_STREAM_ERROR: i32 = -2i32;
            Z_SYNC_FLUSH: i32 = 2i32;
            Z_VERSION_ERROR: i32 = -6i32;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn inflate(z: __il::Gc<crate::Org::BouncyCastle::Utilities::Zlib::ZStream>, f: i32) -> i32;
            inst fn inflateEnd(z: __il::Gc<crate::Org::BouncyCastle::Utilities::Zlib::ZStream>) -> i32;
            inst fn inflateInit(z: __il::Gc<crate::Org::BouncyCastle::Utilities::Zlib::ZStream>, w: i32) -> i32;
            inst fn inflateReset(z: __il::Gc<crate::Org::BouncyCastle::Utilities::Zlib::ZStream>) -> i32;
            inst fn inflateSetDictionary(z: __il::Gc<crate::Org::BouncyCastle::Utilities::Zlib::ZStream>, dictionary: __il::Gc<__il::Il2CppArray<u8>>, dictLength: i32) -> i32;
            inst fn inflateSync(z: __il::Gc<crate::Org::BouncyCastle::Utilities::Zlib::ZStream>) -> i32;
            inst fn inflateSyncPoint(z: __il::Gc<crate::Org::BouncyCastle::Utilities::Zlib::ZStream>) -> i32;
        }
    }
}
