use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Digests+GeneralDigest")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Digests", "GeneralDigest", feature = "Org+BouncyCastle+Crypto+Digests+GeneralDigest")]
    class GeneralDigest: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IDigest,
            crate::Org::BouncyCastle::Utilities::IMemoable,
        }
        fields {
            pub xBuf: __il::Gc<__il::Il2CppArray<u8>>,
            pub xBufOff: i32,
            pub byteCount: i64,
        }
        consts {
            BYTE_LENGTH: i32 = 64i32;
        }
        methods {
            inst fn BlockUpdate(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, length: i32);
            virtual(20) fn Copy() -> __il::Gc<crate::Org::BouncyCastle::Utilities::IMemoable>;
            inst fn CopyIn(t: __il::Gc<crate::Org::BouncyCastle::Crypto::Digests::GeneralDigest>);
            virtual(19) fn DoFinal(output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            inst fn Finish();
            inst fn GetByteLength() -> i32;
            virtual(18) fn GetDigestSize() -> i32;
            ctor fn New_0();
            ctor fn New_GeneralDigest1(t: __il::Gc<crate::Org::BouncyCastle::Crypto::Digests::GeneralDigest>);
            virtual(16) fn ProcessBlock();
            virtual(15) fn ProcessLength(bitLength: i64);
            virtual(14) fn ProcessWord(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32);
            virtual(13) fn Reset_0() = "Reset";
            virtual(21) fn Reset_IMemoable1(t: __il::Gc<crate::Org::BouncyCastle::Utilities::IMemoable>) = "Reset";
            inst fn Update(input: u8);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_GeneralDigest1(t: __il::Gc<crate::Org::BouncyCastle::Crypto::Digests::GeneralDigest>) = ".ctor";
            virtual(17) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
