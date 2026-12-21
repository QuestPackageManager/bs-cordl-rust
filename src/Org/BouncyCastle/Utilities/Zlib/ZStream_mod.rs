use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Utilities+Zlib+ZStream")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Utilities.Zlib", "ZStream", feature = "Org+BouncyCastle+Utilities+Zlib+ZStream")]
    class ZStream: __il::Il2CppObject {
        fields {
            pub next_in: __il::Gc<__il::Il2CppArray<u8>>,
            pub next_in_index: i32,
            pub avail_in: i32,
            pub total_in: i64,
            pub next_out: __il::Gc<__il::Il2CppArray<u8>>,
            pub next_out_index: i32,
            pub avail_out: i32,
            pub total_out: i64,
            pub msg: __il::Gc<__il::Il2CppString>,
            pub dstate: __il::Gc<crate::Org::BouncyCastle::Utilities::Zlib::Deflate>,
            pub istate: __il::Gc<crate::Org::BouncyCastle::Utilities::Zlib::Inflate>,
            pub data_type: i32,
            pub adler: i64,
            pub _adler: __il::Gc<crate::Org::BouncyCastle::Utilities::Zlib::Adler32>,
        }
        consts {
            DEF_WBITS: i32 = 15i32;
            MAX_MEM_LEVEL: i32 = 9i32;
            MAX_WBITS: i32 = 15i32;
            Z_BUF_ERROR: i32 = -5i32;
            Z_DATA_ERROR: i32 = -3i32;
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
            inst fn deflate(flush: i32) -> i32;
            inst fn deflateEnd() -> i32;
            inst fn deflateInit__cordl_bool1(level: i32, nowrap: bool) -> i32 = "deflateInit";
            inst fn deflateInit_i32_0(level: i32) -> i32 = "deflateInit";
            inst fn deflateInit_i32_2(level: i32, bits: i32) -> i32 = "deflateInit";
            inst fn deflateInit_i32__cordl_bool3(level: i32, bits: i32, nowrap: bool) -> i32 = "deflateInit";
            inst fn deflateParams(level: i32, strategy: i32) -> i32;
            inst fn deflateSetDictionary(dictionary: __il::Gc<__il::Il2CppArray<u8>>, dictLength: i32) -> i32;
            inst fn flush_pending();
            inst fn free();
            inst fn inflate(f: i32) -> i32;
            inst fn inflateEnd() -> i32;
            inst fn inflateInit_0() -> i32 = "inflateInit";
            inst fn inflateInit__cordl_bool1(nowrap: bool) -> i32 = "inflateInit";
            inst fn inflateInit_i32_2(w: i32) -> i32 = "inflateInit";
            inst fn inflateInit_i32__cordl_bool3(w: i32, nowrap: bool) -> i32 = "inflateInit";
            inst fn inflateSetDictionary(dictionary: __il::Gc<__il::Il2CppArray<u8>>, dictLength: i32) -> i32;
            inst fn inflateSync() -> i32;
            inst fn read_buf(buf: __il::Gc<__il::Il2CppArray<u8>>, start: i32, _cordl_size: i32) -> i32;
        }
    }
}
