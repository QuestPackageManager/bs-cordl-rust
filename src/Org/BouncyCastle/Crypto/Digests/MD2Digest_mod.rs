use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Digests+MD2Digest")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Digests", "MD2Digest", feature = "Org+BouncyCastle+Crypto+Digests+MD2Digest")]
    class MD2Digest: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IDigest,
            crate::Org::BouncyCastle::Utilities::IMemoable,
        }
        fields {
            pub X: __il::Gc<__il::Il2CppArray<u8>>,
            pub xOff: i32,
            pub M: __il::Gc<__il::Il2CppArray<u8>>,
            pub mOff: i32,
            pub C: __il::Gc<__il::Il2CppArray<u8>>,
            pub COff: i32,
        }
        consts {
            BYTE_LENGTH: i32 = 16i32;
            DigestLength: i32 = 16i32;
        }
        methods {
            inst fn BlockUpdate(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, length: i32);
            inst fn Copy() -> __il::Gc<crate::Org::BouncyCastle::Utilities::IMemoable>;
            inst fn CopyIn(t: __il::Gc<crate::Org::BouncyCastle::Crypto::Digests::MD2Digest>);
            inst fn DoFinal(output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            inst fn GetByteLength() -> i32;
            inst fn GetDigestSize() -> i32;
            ctor fn New_0();
            ctor fn New_MD2Digest1(t: __il::Gc<crate::Org::BouncyCastle::Crypto::Digests::MD2Digest>);
            inst fn ProcessBlock(m: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn ProcessChecksum(m: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn Reset_0() = "Reset";
            inst fn Reset_IMemoable1(other: __il::Gc<crate::Org::BouncyCastle::Utilities::IMemoable>) = "Reset";
            inst fn Update(input: u8);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_MD2Digest1(t: __il::Gc<crate::Org::BouncyCastle::Crypto::Digests::MD2Digest>) = ".ctor";
            inst fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
