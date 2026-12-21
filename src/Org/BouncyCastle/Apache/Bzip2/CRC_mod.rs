use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Apache+Bzip2+CRC")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Apache.Bzip2", "CRC", feature = "Org+BouncyCastle+Apache+Bzip2+CRC")]
    class CRC: __il::Il2CppObject {
        fields {
            pub globalCrc: i32,
        }
        methods {
            inst fn GetFinalCRC() -> i32;
            inst fn GetGlobalCRC() -> i32;
            inst fn InitialiseCRC();
            ctor fn New();
            inst fn SetGlobalCRC(newCrc: i32);
            inst fn UpdateCRC(inCh: i32);
            inst fn _ctor() = ".ctor";
        }
    }
}
