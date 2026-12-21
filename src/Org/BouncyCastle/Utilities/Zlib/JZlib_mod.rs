use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Utilities+Zlib+JZlib")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Utilities.Zlib", "JZlib", feature = "Org+BouncyCastle+Utilities+Zlib+JZlib")]
    class JZlib: __il::Il2CppObject {
        consts {
            Z_BEST_COMPRESSION: i32 = 9i32;
            Z_BEST_SPEED: i32 = 1i32;
            Z_BUF_ERROR: i32 = -5i32;
            Z_DATA_ERROR: i32 = -3i32;
            Z_DEFAULT_COMPRESSION: i32 = -1i32;
            Z_DEFAULT_STRATEGY: i32 = 0i32;
            Z_ERRNO: i32 = -1i32;
            Z_FILTERED: i32 = 1i32;
            Z_FINISH: i32 = 4i32;
            Z_FULL_FLUSH: i32 = 3i32;
            Z_HUFFMAN_ONLY: i32 = 2i32;
            Z_MEM_ERROR: i32 = -4i32;
            Z_NEED_DICT: i32 = 2i32;
            Z_NO_COMPRESSION: i32 = 0i32;
            Z_NO_FLUSH: i32 = 0i32;
            Z_OK: i32 = 0i32;
            Z_PARTIAL_FLUSH: i32 = 1i32;
            Z_STREAM_END: i32 = 1i32;
            Z_STREAM_ERROR: i32 = -2i32;
            Z_SYNC_FLUSH: i32 = 2i32;
            Z_VERSION_ERROR: i32 = -6i32;
            _version: &'static str = "1.0.7";
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            static fn version() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
