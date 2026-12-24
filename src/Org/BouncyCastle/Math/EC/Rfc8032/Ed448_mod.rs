use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+Rfc8032+Ed448")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC.Rfc8032", "Ed448", feature = "Org+BouncyCastle+Math+EC+Rfc8032+Ed448")]
    class Ed448: __il::Il2CppObject, contract = Ed448_Methods {
        consts {
            C_d: i32 = -39081i32;
            L4_0: i32 = 43969588i32;
            L4_1: i32 = 30366549i32;
            L4_2: i32 = 163752818i32;
            L4_3: i32 = 258169998i32;
            L4_4: i32 = 96434764i32;
            L4_5: i32 = 227822194i32;
            L4_6: i32 = 149865618i32;
            L4_7: i32 = 550336261i32;
            L_0: i32 = 78101261i32;
            L_1: i32 = 141809365i32;
            L_2: i32 = 175155932i32;
            L_3: i32 = 64542499i32;
            L_4: i32 = 158326419i32;
            L_5: i32 = 191173276i32;
            L_6: i32 = 104575268i32;
            L_7: i32 = 137584065i32;
            M26UL: u64 = 67108863u64;
            M28UL: u64 = 268435455u64;
            PointBytes: i32 = 57i32;
            PrecompBlocks: i32 = 5i32;
            PrecompMask: i32 = 15i32;
            PrecompPoints: i32 = 16i32;
            PrecompSpacing: i32 = 18i32;
            PrecompTeeth: i32 = 5i32;
            ScalarBytes: i32 = 57i32;
            ScalarUints: i32 = 14i32;
            WnafWidthBase: i32 = 7i32;
        }
        types {
            #[cfg(feature = "Org+BouncyCastle+Math+EC+Rfc8032+Ed448+Algorithm")]
            pub Algorithm = crate::Org::BouncyCastle::Math::EC::Rfc8032::Ed448_Algorithm;
            #[cfg(feature = "Org+BouncyCastle+Math+EC+Rfc8032+Ed448+PointExt")]
            pub PointExt = crate::Org::BouncyCastle::Math::EC::Rfc8032::Ed448_PointExt;
            #[cfg(feature = "Org+BouncyCastle+Math+EC+Rfc8032+Ed448+PointPrecomp")]
            pub PointPrecomp = crate::Org::BouncyCastle::Math::EC::Rfc8032::Ed448_PointPrecomp;
        }
        methods {
            static fn CalculateS(r: __il::Gc<__il::Il2CppArray<u8>>, k: __il::Gc<__il::Il2CppArray<u8>>, s: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn CheckContextVar(ctx: __il::Gc<__il::Il2CppArray<u8>>) -> bool;
            static fn CheckPointVar(p: __il::Gc<__il::Il2CppArray<u8>>) -> bool;
            static fn CheckPoint_Il2CppArray1(x: __il::Gc<__il::Il2CppArray<u32>>, y: __il::Gc<__il::Il2CppArray<u32>>, z: __il::Gc<__il::Il2CppArray<u32>>) -> i32 = "CheckPoint";
            static fn CheckPoint_Il2CppArray_Il2CppArray0(x: __il::Gc<__il::Il2CppArray<u32>>, y: __il::Gc<__il::Il2CppArray<u32>>) -> i32 = "CheckPoint";
            static fn CheckScalarVar(s: __il::Gc<__il::Il2CppArray<u8>>) -> bool;
            static fn CreatePrehash() -> __il::Gc<crate::Org::BouncyCastle::Crypto::IXof>;
            static fn CreateXof() -> __il::Gc<crate::Org::BouncyCastle::Crypto::IXof>;
            static fn Decode16(bs: __il::Gc<__il::Il2CppArray<u8>>, off: i32) -> u32;
            static fn Decode24(bs: __il::Gc<__il::Il2CppArray<u8>>, off: i32) -> u32;
            static fn Decode32_Il2CppArray_i32_0(bs: __il::Gc<__il::Il2CppArray<u8>>, off: i32) -> u32 = "Decode32";
            static fn Decode32_Il2CppArray_i32_i32_1(bs: __il::Gc<__il::Il2CppArray<u8>>, bsOff: i32, n: __il::Gc<__il::Il2CppArray<u32>>, nOff: i32, nLen: i32) = "Decode32";
            static fn DecodePointVar(p: __il::Gc<__il::Il2CppArray<u8>>, pOff: i32, negate: bool, r: __il::Gc<crate::Org::BouncyCastle::Math::EC::Rfc8032::Ed448_PointExt>) -> bool;
            static fn DecodeScalar(k: __il::Gc<__il::Il2CppArray<u8>>, kOff: i32, n: __il::Gc<__il::Il2CppArray<u32>>);
            static fn Dom4(d: __il::Gc<crate::Org::BouncyCastle::Crypto::IXof>, x: u8, y: __il::Gc<__il::Il2CppArray<u8>>);
            static fn Encode24(n: u32, bs: __il::Gc<__il::Il2CppArray<u8>>, off: i32);
            static fn Encode32(n: u32, bs: __il::Gc<__il::Il2CppArray<u8>>, off: i32);
            static fn Encode56(n: u64, bs: __il::Gc<__il::Il2CppArray<u8>>, off: i32);
            static fn EncodePoint(p: __il::Gc<crate::Org::BouncyCastle::Math::EC::Rfc8032::Ed448_PointExt>, r: __il::Gc<__il::Il2CppArray<u8>>, rOff: i32) -> i32;
            static fn GeneratePrivateKey(random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>, k: __il::Gc<__il::Il2CppArray<u8>>);
            static fn GeneratePublicKey(sk: __il::Gc<__il::Il2CppArray<u8>>, skOff: i32, pk: __il::Gc<__il::Il2CppArray<u8>>, pkOff: i32);
            static fn GetWnafVar(n: __il::Gc<__il::Il2CppArray<u32>>, width: i32) -> __il::Gc<__il::Il2CppArray<i8>>;
            static fn ImplSign_IXof_Il2CppArray_Il2CppArray_i32_Il2CppArray_u8_Il2CppArray_i32_Il2CppArray_i32_0(d: __il::Gc<crate::Org::BouncyCastle::Crypto::IXof>, h: __il::Gc<__il::Il2CppArray<u8>>, s: __il::Gc<__il::Il2CppArray<u8>>, pk: __il::Gc<__il::Il2CppArray<u8>>, pkOff: i32, ctx: __il::Gc<__il::Il2CppArray<u8>>, phflag: u8, m: __il::Gc<__il::Il2CppArray<u8>>, mOff: i32, mLen: i32, sig: __il::Gc<__il::Il2CppArray<u8>>, sigOff: i32) = "ImplSign";
            static fn ImplSign_Il2CppArray_i32_i32_Il2CppArray_u8_Il2CppArray_i32_Il2CppArray_i32_2(sk: __il::Gc<__il::Il2CppArray<u8>>, skOff: i32, pk: __il::Gc<__il::Il2CppArray<u8>>, pkOff: i32, ctx: __il::Gc<__il::Il2CppArray<u8>>, phflag: u8, m: __il::Gc<__il::Il2CppArray<u8>>, mOff: i32, mLen: i32, sig: __il::Gc<__il::Il2CppArray<u8>>, sigOff: i32) = "ImplSign";
            static fn ImplSign_Il2CppArray_i32_u8_Il2CppArray_i32_i32_Il2CppArray1(sk: __il::Gc<__il::Il2CppArray<u8>>, skOff: i32, ctx: __il::Gc<__il::Il2CppArray<u8>>, phflag: u8, m: __il::Gc<__il::Il2CppArray<u8>>, mOff: i32, mLen: i32, sig: __il::Gc<__il::Il2CppArray<u8>>, sigOff: i32) = "ImplSign";
            static fn ImplVerify(sig: __il::Gc<__il::Il2CppArray<u8>>, sigOff: i32, pk: __il::Gc<__il::Il2CppArray<u8>>, pkOff: i32, ctx: __il::Gc<__il::Il2CppArray<u8>>, phflag: u8, m: __il::Gc<__il::Il2CppArray<u8>>, mOff: i32, mLen: i32) -> bool;
            ctor fn New();
            static fn PointAddPrecomp(p: __il::Gc<crate::Org::BouncyCastle::Math::EC::Rfc8032::Ed448_PointPrecomp>, r: __il::Gc<crate::Org::BouncyCastle::Math::EC::Rfc8032::Ed448_PointExt>);
            static fn PointAddVar(negate: bool, p: __il::Gc<crate::Org::BouncyCastle::Math::EC::Rfc8032::Ed448_PointExt>, r: __il::Gc<crate::Org::BouncyCastle::Math::EC::Rfc8032::Ed448_PointExt>);
            static fn PointCopy(p: __il::Gc<crate::Org::BouncyCastle::Math::EC::Rfc8032::Ed448_PointExt>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::Rfc8032::Ed448_PointExt>;
            static fn PointDouble(r: __il::Gc<crate::Org::BouncyCastle::Math::EC::Rfc8032::Ed448_PointExt>);
            static fn PointExtendXY(p: __il::Gc<crate::Org::BouncyCastle::Math::EC::Rfc8032::Ed448_PointExt>);
            static fn PointLookup(block: i32, index: i32, p: __il::Gc<crate::Org::BouncyCastle::Math::EC::Rfc8032::Ed448_PointPrecomp>);
            static fn PointPrecompVar(p: __il::Gc<crate::Org::BouncyCastle::Math::EC::Rfc8032::Ed448_PointExt>, count: i32) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::EC::Rfc8032::Ed448_PointExt>>>;
            static fn PointSetNeutral(p: __il::Gc<crate::Org::BouncyCastle::Math::EC::Rfc8032::Ed448_PointExt>);
            static fn Precompute();
            static fn PruneScalar(n: __il::Gc<__il::Il2CppArray<u8>>, nOff: i32, r: __il::Gc<__il::Il2CppArray<u8>>);
            static fn ReduceScalar(n: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn ScalarMultBase(k: __il::Gc<__il::Il2CppArray<u8>>, r: __il::Gc<crate::Org::BouncyCastle::Math::EC::Rfc8032::Ed448_PointExt>);
            static fn ScalarMultBaseEncoded(k: __il::Gc<__il::Il2CppArray<u8>>, r: __il::Gc<__il::Il2CppArray<u8>>, rOff: i32);
            static fn ScalarMultBaseXY(k: __il::Gc<__il::Il2CppArray<u8>>, kOff: i32, x: __il::Gc<__il::Il2CppArray<u32>>, y: __il::Gc<__il::Il2CppArray<u32>>);
            static fn ScalarMultStrausVar(nb: __il::Gc<__il::Il2CppArray<u32>>, np: __il::Gc<__il::Il2CppArray<u32>>, p: __il::Gc<crate::Org::BouncyCastle::Math::EC::Rfc8032::Ed448_PointExt>, r: __il::Gc<crate::Org::BouncyCastle::Math::EC::Rfc8032::Ed448_PointExt>);
            static fn SignPrehash_IXof_Il2CppArray_i32_2(sk: __il::Gc<__il::Il2CppArray<u8>>, skOff: i32, ctx: __il::Gc<__il::Il2CppArray<u8>>, ph: __il::Gc<crate::Org::BouncyCastle::Crypto::IXof>, sig: __il::Gc<__il::Il2CppArray<u8>>, sigOff: i32) = "SignPrehash";
            static fn SignPrehash_Il2CppArray_i32_Il2CppArray_i32_0(sk: __il::Gc<__il::Il2CppArray<u8>>, skOff: i32, ctx: __il::Gc<__il::Il2CppArray<u8>>, ph: __il::Gc<__il::Il2CppArray<u8>>, phOff: i32, sig: __il::Gc<__il::Il2CppArray<u8>>, sigOff: i32) = "SignPrehash";
            static fn SignPrehash_i32_Il2CppArray_IXof_Il2CppArray_i32_3(sk: __il::Gc<__il::Il2CppArray<u8>>, skOff: i32, pk: __il::Gc<__il::Il2CppArray<u8>>, pkOff: i32, ctx: __il::Gc<__il::Il2CppArray<u8>>, ph: __il::Gc<crate::Org::BouncyCastle::Crypto::IXof>, sig: __il::Gc<__il::Il2CppArray<u8>>, sigOff: i32) = "SignPrehash";
            static fn SignPrehash_i32_Il2CppArray_Il2CppArray_i32_Il2CppArray_i32_1(sk: __il::Gc<__il::Il2CppArray<u8>>, skOff: i32, pk: __il::Gc<__il::Il2CppArray<u8>>, pkOff: i32, ctx: __il::Gc<__il::Il2CppArray<u8>>, ph: __il::Gc<__il::Il2CppArray<u8>>, phOff: i32, sig: __il::Gc<__il::Il2CppArray<u8>>, sigOff: i32) = "SignPrehash";
            static fn Sign_Il2CppArray_i32_i32_Il2CppArray0(sk: __il::Gc<__il::Il2CppArray<u8>>, skOff: i32, ctx: __il::Gc<__il::Il2CppArray<u8>>, m: __il::Gc<__il::Il2CppArray<u8>>, mOff: i32, mLen: i32, sig: __il::Gc<__il::Il2CppArray<u8>>, sigOff: i32) = "Sign";
            static fn Sign_i32_Il2CppArray_Il2CppArray_i32_Il2CppArray_i32_1(sk: __il::Gc<__il::Il2CppArray<u8>>, skOff: i32, pk: __il::Gc<__il::Il2CppArray<u8>>, pkOff: i32, ctx: __il::Gc<__il::Il2CppArray<u8>>, m: __il::Gc<__il::Il2CppArray<u8>>, mOff: i32, mLen: i32, sig: __il::Gc<__il::Il2CppArray<u8>>, sigOff: i32) = "Sign";
            static fn Verify(sig: __il::Gc<__il::Il2CppArray<u8>>, sigOff: i32, pk: __il::Gc<__il::Il2CppArray<u8>>, pkOff: i32, ctx: __il::Gc<__il::Il2CppArray<u8>>, m: __il::Gc<__il::Il2CppArray<u8>>, mOff: i32, mLen: i32) -> bool;
            static fn VerifyPrehash_IXof1(sig: __il::Gc<__il::Il2CppArray<u8>>, sigOff: i32, pk: __il::Gc<__il::Il2CppArray<u8>>, pkOff: i32, ctx: __il::Gc<__il::Il2CppArray<u8>>, ph: __il::Gc<crate::Org::BouncyCastle::Crypto::IXof>) -> bool = "VerifyPrehash";
            static fn VerifyPrehash_Il2CppArray_i32_0(sig: __il::Gc<__il::Il2CppArray<u8>>, sigOff: i32, pk: __il::Gc<__il::Il2CppArray<u8>>, pkOff: i32, ctx: __il::Gc<__il::Il2CppArray<u8>>, ph: __il::Gc<__il::Il2CppArray<u8>>, phOff: i32) -> bool = "VerifyPrehash";
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+Rfc8032+Ed448+Algorithm")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC.Rfc8032", "Ed448/Algorithm")]
    enum Ed448_Algorithm: i32 {
        Ed448 = 0i32,
        Ed448ph = 1i32,
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+Rfc8032+Ed448+PointExt")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC.Rfc8032", "Ed448/PointExt", feature = "Org+BouncyCastle+Math+EC+Rfc8032+Ed448+PointExt")]
    class Ed448_PointExt: __il::Il2CppObject {
        fields {
            pub x: __il::Gc<__il::Il2CppArray<u32>>,
            pub y: __il::Gc<__il::Il2CppArray<u32>>,
            pub z: __il::Gc<__il::Il2CppArray<u32>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+Rfc8032+Ed448+PointPrecomp")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC.Rfc8032", "Ed448/PointPrecomp", feature = "Org+BouncyCastle+Math+EC+Rfc8032+Ed448+PointPrecomp")]
    class Ed448_PointPrecomp: __il::Il2CppObject {
        fields {
            pub x: __il::Gc<__il::Il2CppArray<u32>>,
            pub y: __il::Gc<__il::Il2CppArray<u32>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
