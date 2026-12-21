use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Utilities+Zlib+InfBlocks")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Utilities.Zlib", "InfBlocks", feature = "Org+BouncyCastle+Utilities+Zlib+InfBlocks")]
    class InfBlocks: __il::Il2CppObject {
        fields {
            pub mode: i32,
            pub left: i32,
            pub table: i32,
            pub index: i32,
            pub blens: __il::Gc<__il::Il2CppArray<i32>>,
            pub bb: __il::Gc<__il::Il2CppArray<i32>>,
            pub tb: __il::Gc<__il::Il2CppArray<i32>>,
            pub codes: __il::Gc<crate::Org::BouncyCastle::Utilities::Zlib::InfCodes>,
            pub last: i32,
            pub bitk: i32,
            pub bitb: i32,
            pub hufts: __il::Gc<__il::Il2CppArray<i32>>,
            pub window: __il::Gc<__il::Il2CppArray<u8>>,
            pub end: i32,
            pub read: i32,
            pub write: i32,
            pub checkfn: __il::Gc<__il::Il2CppObject>,
            pub check: i64,
            pub inftree: __il::Gc<crate::Org::BouncyCastle::Utilities::Zlib::InfTree>,
        }
        consts {
            BAD: i32 = 9i32;
            BTREE: i32 = 4i32;
            CODES: i32 = 6i32;
            DONE: i32 = 8i32;
            DRY: i32 = 7i32;
            DTREE: i32 = 5i32;
            LENS: i32 = 1i32;
            MANY: i32 = 1440i32;
            STORED: i32 = 2i32;
            TABLE: i32 = 3i32;
            TYPE: i32 = 0i32;
            Z_BUF_ERROR: i32 = -5i32;
            Z_DATA_ERROR: i32 = -3i32;
            Z_ERRNO: i32 = -1i32;
            Z_MEM_ERROR: i32 = -4i32;
            Z_NEED_DICT: i32 = 2i32;
            Z_OK: i32 = 0i32;
            Z_STREAM_END: i32 = 1i32;
            Z_STREAM_ERROR: i32 = -2i32;
            Z_VERSION_ERROR: i32 = -6i32;
        }
        methods {
            ctor fn New(z: __il::Gc<crate::Org::BouncyCastle::Utilities::Zlib::ZStream>, checkfn: __il::Gc<__il::Il2CppObject>, w: i32);
            inst fn _ctor(z: __il::Gc<crate::Org::BouncyCastle::Utilities::Zlib::ZStream>, checkfn: __il::Gc<__il::Il2CppObject>, w: i32) = ".ctor";
            inst fn free(z: __il::Gc<crate::Org::BouncyCastle::Utilities::Zlib::ZStream>);
            inst fn inflate_flush(z: __il::Gc<crate::Org::BouncyCastle::Utilities::Zlib::ZStream>, r: i32) -> i32;
            inst fn proc(z: __il::Gc<crate::Org::BouncyCastle::Utilities::Zlib::ZStream>, r: i32) -> i32;
            inst fn reset(z: __il::Gc<crate::Org::BouncyCastle::Utilities::Zlib::ZStream>, c: __il::Gc<__il::Il2CppArray<i64>>);
            inst fn set_dictionary(d: __il::Gc<__il::Il2CppArray<u8>>, start: i32, n: i32);
            inst fn sync_point() -> i32;
        }
    }
}
