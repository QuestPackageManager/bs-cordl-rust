use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Digests+SkeinDigest")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Digests", "SkeinDigest", feature = "Org+BouncyCastle+Crypto+Digests+SkeinDigest")]
    class SkeinDigest: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IDigest,
            crate::Org::BouncyCastle::Utilities::IMemoable,
        }
        fields {
            pub engine: __il::Gc<crate::Org::BouncyCastle::Crypto::Digests::SkeinEngine>,
        }
        consts {
            SKEIN_1024: i32 = 1024i32;
            SKEIN_256: i32 = 256i32;
            SKEIN_512: i32 = 512i32;
        }
        methods {
            inst fn BlockUpdate(inBytes: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, len: i32);
            inst fn Copy() -> __il::Gc<crate::Org::BouncyCastle::Utilities::IMemoable>;
            inst fn DoFinal(outBytes: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            inst fn GetByteLength() -> i32;
            inst fn GetDigestSize() -> i32;
            inst fn Init(parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::SkeinParameters>);
            ctor fn New_SkeinDigest1(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::Digests::SkeinDigest>);
            ctor fn New_i32_i32_0(stateSizeBits: i32, digestSizeBits: i32);
            inst fn Reset_1() = "Reset";
            inst fn Reset_IMemoable0(other: __il::Gc<crate::Org::BouncyCastle::Utilities::IMemoable>) = "Reset";
            inst fn Update(inByte: u8);
            inst fn _ctor_SkeinDigest1(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::Digests::SkeinDigest>) = ".ctor";
            inst fn _ctor_i32_i32_0(stateSizeBits: i32, digestSizeBits: i32) = ".ctor";
            inst fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
