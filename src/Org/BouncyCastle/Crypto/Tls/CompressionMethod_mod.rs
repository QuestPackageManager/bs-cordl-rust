use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+CompressionMethod")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "CompressionMethod", feature = "Org+BouncyCastle+Crypto+Tls+CompressionMethod")]
    class CompressionMethod: __il::Il2CppObject, contract = CompressionMethod_Methods {
        consts {
            DEFLATE: u8 = 1u8;
            cls_null: u8 = 0u8;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
