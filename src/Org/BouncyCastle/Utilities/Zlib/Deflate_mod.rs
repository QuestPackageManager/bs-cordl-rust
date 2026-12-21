use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Utilities+Zlib+Deflate")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Utilities.Zlib", "Deflate", feature = "Org+BouncyCastle+Utilities+Zlib+Deflate")]
    class Deflate: __il::Il2CppObject {
        fields {
            pub strm: __il::Gc<crate::Org::BouncyCastle::Utilities::Zlib::ZStream>,
            pub status: i32,
            pub pending_buf: __il::Gc<__il::Il2CppArray<u8>>,
            pub pending_out: i32,
            pub pending: i32,
            pub noheader: i32,
            pub data_type: u8,
            pub method: u8,
            pub last_flush: i32,
            pub w_size: i32,
            pub w_bits: i32,
            pub w_mask: i32,
            pub window: __il::Gc<__il::Il2CppArray<u8>>,
            pub window_size: i32,
            pub prev: __il::Gc<__il::Il2CppArray<i16>>,
            pub head: __il::Gc<__il::Il2CppArray<i16>>,
            pub ins_h: i32,
            pub hash_size: i32,
            pub hash_bits: i32,
            pub hash_mask: i32,
            pub hash_shift: i32,
            pub block_start: i32,
            pub match_length: i32,
            pub prev_match: i32,
            pub match_available: i32,
            pub strstart: i32,
            pub match_start: i32,
            pub lookahead: i32,
            pub prev_length: i32,
            pub max_chain_length: i32,
            pub max_lazy_match: i32,
            pub level: i32,
            pub strategy: i32,
            pub good_match: i32,
            pub nice_match: i32,
            pub dyn_ltree: __il::Gc<__il::Il2CppArray<i16>>,
            pub dyn_dtree: __il::Gc<__il::Il2CppArray<i16>>,
            pub bl_tree: __il::Gc<__il::Il2CppArray<i16>>,
            pub l_desc: __il::Gc<crate::Org::BouncyCastle::Utilities::Zlib::Tree>,
            pub d_desc: __il::Gc<crate::Org::BouncyCastle::Utilities::Zlib::Tree>,
            pub bl_desc: __il::Gc<crate::Org::BouncyCastle::Utilities::Zlib::Tree>,
            pub bl_count: __il::Gc<__il::Il2CppArray<i16>>,
            pub heap: __il::Gc<__il::Il2CppArray<i32>>,
            pub heap_len: i32,
            pub heap_max: i32,
            pub depth: __il::Gc<__il::Il2CppArray<u8>>,
            pub l_buf: i32,
            pub lit_bufsize: i32,
            pub last_lit: i32,
            pub d_buf: i32,
            pub opt_len: i32,
            pub static_len: i32,
            pub matches: i32,
            pub last_eob_len: i32,
            pub bi_buf: u32,
            pub bi_valid: i32,
        }
        consts {
            BL_CODES: i32 = 19i32;
            BUSY_STATE: i32 = 113i32;
            BlockDone: i32 = 1i32;
            Buf_size: i32 = 16i32;
            DEF_MEM_LEVEL: i32 = 8i32;
            DYN_TREES: i32 = 2i32;
            D_CODES: i32 = 30i32;
            END_BLOCK: i32 = 256i32;
            FAST: i32 = 1i32;
            FINISH_STATE: i32 = 666i32;
            FinishDone: i32 = 3i32;
            FinishStarted: i32 = 2i32;
            HEAP_SIZE: i32 = 573i32;
            INIT_STATE: i32 = 42i32;
            LENGTH_CODES: i32 = 29i32;
            LITERALS: i32 = 256i32;
            L_CODES: i32 = 286i32;
            MAX_BITS: i32 = 15i32;
            MAX_MATCH: i32 = 258i32;
            MAX_MEM_LEVEL: i32 = 9i32;
            MAX_WBITS: i32 = 15i32;
            MIN_LOOKAHEAD: i32 = 262i32;
            MIN_MATCH: i32 = 3i32;
            NeedMore: i32 = 0i32;
            PRESET_DICT: i32 = 32i32;
            REPZ_11_138: i32 = 18i32;
            REPZ_3_10: i32 = 17i32;
            REP_3_6: i32 = 16i32;
            SLOW: i32 = 2i32;
            STATIC_TREES: i32 = 1i32;
            STORED: i32 = 0i32;
            STORED_BLOCK: i32 = 0i32;
            Z_ASCII: i32 = 1i32;
            Z_BINARY: i32 = 0i32;
            Z_BUF_ERROR: i32 = -5i32;
            Z_DATA_ERROR: i32 = -3i32;
            Z_DEFAULT_COMPRESSION: i32 = -1i32;
            Z_DEFAULT_STRATEGY: i32 = 0i32;
            Z_DEFLATED: i32 = 8i32;
            Z_ERRNO: i32 = -1i32;
            Z_FILTERED: i32 = 1i32;
            Z_FINISH: i32 = 4i32;
            Z_FULL_FLUSH: i32 = 3i32;
            Z_HUFFMAN_ONLY: i32 = 2i32;
            Z_MEM_ERROR: i32 = -4i32;
            Z_NEED_DICT: i32 = 2i32;
            Z_NO_FLUSH: i32 = 0i32;
            Z_OK: i32 = 0i32;
            Z_PARTIAL_FLUSH: i32 = 1i32;
            Z_STREAM_END: i32 = 1i32;
            Z_STREAM_ERROR: i32 = -2i32;
            Z_SYNC_FLUSH: i32 = 2i32;
            Z_UNKNOWN: i32 = 2i32;
            Z_VERSION_ERROR: i32 = -6i32;
        }
        types {
            #[cfg(feature = "Org+BouncyCastle+Utilities+Zlib+Deflate+Config")]
            pub Config = crate::Org::BouncyCastle::Utilities::Zlib::Deflate_Config;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn _tr_align();
            inst fn _tr_flush_block(buf: i32, stored_len: i32, eof: bool);
            inst fn _tr_stored_block(buf: i32, stored_len: i32, eof: bool);
            inst fn _tr_tally(dist: i32, lc: i32) -> bool;
            inst fn bi_flush();
            inst fn bi_windup();
            inst fn build_bl_tree() -> i32;
            inst fn compress_block(ltree: __il::Gc<__il::Il2CppArray<i16>>, dtree: __il::Gc<__il::Il2CppArray<i16>>);
            inst fn copy_block(buf: i32, len: i32, header: bool);
            inst fn deflate(strm: __il::Gc<crate::Org::BouncyCastle::Utilities::Zlib::ZStream>, flush: i32) -> i32;
            inst fn deflateEnd() -> i32;
            inst fn deflateInit2(strm: __il::Gc<crate::Org::BouncyCastle::Utilities::Zlib::ZStream>, level: i32, method: i32, windowBits: i32, memLevel: i32, strategy: i32) -> i32;
            inst fn deflateInit_ZStream_i32_1(strm: __il::Gc<crate::Org::BouncyCastle::Utilities::Zlib::ZStream>, level: i32) -> i32 = "deflateInit";
            inst fn deflateInit_i32_0(strm: __il::Gc<crate::Org::BouncyCastle::Utilities::Zlib::ZStream>, level: i32, bits: i32) -> i32 = "deflateInit";
            inst fn deflateParams(strm: __il::Gc<crate::Org::BouncyCastle::Utilities::Zlib::ZStream>, _level: i32, _strategy: i32) -> i32;
            inst fn deflateReset(strm: __il::Gc<crate::Org::BouncyCastle::Utilities::Zlib::ZStream>) -> i32;
            inst fn deflateSetDictionary(strm: __il::Gc<crate::Org::BouncyCastle::Utilities::Zlib::ZStream>, dictionary: __il::Gc<__il::Il2CppArray<u8>>, dictLength: i32) -> i32;
            inst fn deflate_fast(flush: i32) -> i32;
            inst fn deflate_slow(flush: i32) -> i32;
            inst fn deflate_stored(flush: i32) -> i32;
            inst fn fill_window();
            inst fn flush_block_only(eof: bool);
            inst fn init_block();
            inst fn lm_init();
            inst fn longest_match(cur_match: i32) -> i32;
            inst fn pqdownheap(tree: __il::Gc<__il::Il2CppArray<i16>>, k: i32);
            inst fn putShortMSB(b: i32);
            inst fn put_byte_Il2CppArray_i32_i32_0(p: __il::Gc<__il::Il2CppArray<u8>>, start: i32, len: i32) = "put_byte";
            inst fn put_byte_u8_1(c: u8) = "put_byte";
            inst fn put_short(w: i32);
            inst fn scan_tree(tree: __il::Gc<__il::Il2CppArray<i16>>, max_code: i32);
            inst fn send_all_trees(lcodes: i32, dcodes: i32, blcodes: i32);
            inst fn send_bits(val: i32, length: i32);
            inst fn send_code(c: i32, tree: __il::Gc<__il::Il2CppArray<i16>>);
            inst fn send_tree(tree: __il::Gc<__il::Il2CppArray<i16>>, max_code: i32);
            inst fn set_data_type();
            static fn smaller(tree: __il::Gc<__il::Il2CppArray<i16>>, n: i32, m: i32, depth: __il::Gc<__il::Il2CppArray<u8>>) -> bool;
            inst fn tr_init();
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Utilities+Zlib+Deflate+Config")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Utilities.Zlib", "Deflate/Config", feature = "Org+BouncyCastle+Utilities+Zlib+Deflate+Config")]
    class Deflate_Config: __il::Il2CppObject {
        fields {
            pub good_length: i32,
            pub max_lazy: i32,
            pub nice_length: i32,
            pub max_chain: i32,
            pub func: i32,
        }
        methods {
            ctor fn New(good_length: i32, max_lazy: i32, nice_length: i32, max_chain: i32, func: i32);
            inst fn _ctor(good_length: i32, max_lazy: i32, nice_length: i32, max_chain: i32, func: i32) = ".ctor";
        }
    }
}
