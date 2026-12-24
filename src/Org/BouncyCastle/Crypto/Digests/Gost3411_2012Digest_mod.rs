use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Digests+Gost3411_2012Digest")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Digests", "Gost3411_2012Digest", feature = "Org+BouncyCastle+Crypto+Digests+Gost3411_2012Digest")]
    class Gost3411_2012Digest: __il::Il2CppObject, contract = Gost3411_2012Digest_Methods {
        implements {
            crate::Org::BouncyCastle::Crypto::IDigest,
            crate::Org::BouncyCastle::Utilities::IMemoable,
        }
        fields {
            pub IV: __il::Gc<__il::Il2CppArray<u8>>,
            pub N: __il::Gc<__il::Il2CppArray<u8>>,
            pub Sigma: __il::Gc<__il::Il2CppArray<u8>>,
            pub Ki: __il::Gc<__il::Il2CppArray<u8>>,
            pub m: __il::Gc<__il::Il2CppArray<u8>>,
            pub h: __il::Gc<__il::Il2CppArray<u8>>,
            pub tmp: __il::Gc<__il::Il2CppArray<u8>>,
            pub block: __il::Gc<__il::Il2CppArray<u8>>,
            pub bOff: i32,
        }
        methods {
            inst fn BlockUpdate(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, len: i32);
            abstract(14) fn Copy() -> __il::Gc<crate::Org::BouncyCastle::Utilities::IMemoable>;
            virtual(15) fn DoFinal(output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            inst fn E(K: __il::Gc<__il::Il2CppArray<u8>>, m: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn F(V: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn GetByteLength() -> i32;
            abstract(16) fn GetDigestSize() -> i32;
            ctor fn New(IV: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn Reset_0() = "Reset";
            inst fn Reset_IMemoable1(other: __il::Gc<crate::Org::BouncyCastle::Utilities::IMemoable>) = "Reset";
            inst fn Update(input: u8);
            inst fn _ctor(IV: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn addMod512_Il2CppArray1(A: __il::Gc<__il::Il2CppArray<u8>>, B: __il::Gc<__il::Il2CppArray<u8>>) = "addMod512";
            inst fn addMod512_i32_0(A: __il::Gc<__il::Il2CppArray<u8>>, num: i32) = "addMod512";
            inst fn g_N(h: __il::Gc<__il::Il2CppArray<u8>>, N: __il::Gc<__il::Il2CppArray<u8>>, m: __il::Gc<__il::Il2CppArray<u8>>);
            abstract(13) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
            inst fn reverse(src: __il::Gc<__il::Il2CppArray<u8>>, dst: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn xor512(A: __il::Gc<__il::Il2CppArray<u8>>, B: __il::Gc<__il::Il2CppArray<u8>>);
        }
    }
}
