use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+PublicKeyAlgorithmTag")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg", "PublicKeyAlgorithmTag")]
    enum PublicKeyAlgorithmTag: i32 {
        RsaGeneral = 1i32,
        RsaEncrypt = 2i32,
        RsaSign = 3i32,
        ElGamalEncrypt = 16i32,
        Dsa = 17i32,
        EC = 18i32,
        ECDsa = 19i32,
        ElGamalGeneral = 20i32,
        DiffieHellman = 21i32,
        EdDsa = 22i32,
        Experimental_1 = 100i32,
        Experimental_2 = 101i32,
        Experimental_3 = 102i32,
        Experimental_4 = 103i32,
        Experimental_5 = 104i32,
        Experimental_6 = 105i32,
        Experimental_7 = 106i32,
        Experimental_8 = 107i32,
        Experimental_9 = 108i32,
        Experimental_10 = 109i32,
        Experimental_11 = 110i32,
        ;
        ECDH = EC,
    }
}
