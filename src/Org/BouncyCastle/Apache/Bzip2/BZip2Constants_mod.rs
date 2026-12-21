use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Apache+Bzip2+BZip2Constants")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Apache.Bzip2", "BZip2Constants", feature = "Org+BouncyCastle+Apache+Bzip2+BZip2Constants")]
    class BZip2Constants: __il::Il2CppObject {
        consts {
            G_SIZE: i32 = 50i32;
            MAX_ALPHA_SIZE: i32 = 258i32;
            MAX_CODE_LEN: i32 = 23i32;
            MAX_SELECTORS: i32 = 18002i32;
            NUM_OVERSHOOT_BYTES: i32 = 20i32;
            N_GROUPS: i32 = 6i32;
            N_ITERS: i32 = 4i32;
            RUNA: i32 = 0i32;
            RUNB: i32 = 1i32;
            baseBlockSize: i32 = 100000i32;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
