use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+Rfc8032+Ed25519")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC.Rfc8032", "Ed25519", feature = "Org+BouncyCastle+Math+EC+Rfc8032+Ed25519")]
    class Ed25519: __il::Il2CppObject, contract = Ed25519_Methods {
        consts {
            L0: i32 = -50998291i32;
            L1: i32 = 19280294i32;
            L2: i32 = 127719000i32;
            L3: i32 = -6428113i32;
            L4: i32 = 5343i32;
            M28L: i64 = 268435455i64;
            M32L: i64 = 4294967295i64;
            PointBytes: i32 = 32i32;
            PrecompBlocks: i32 = 8i32;
            PrecompMask: i32 = 7i32;
            PrecompPoints: i32 = 8i32;
            PrecompSpacing: i32 = 8i32;
            PrecompTeeth: i32 = 4i32;
            ScalarBytes: i32 = 32i32;
            ScalarUints: i32 = 8i32;
            WnafWidthBase: i32 = 7i32;
        }
        types {
            #[cfg(feature = "Org+BouncyCastle+Math+EC+Rfc8032+Ed25519+Algorithm")]
            pub Algorithm = crate::Org::BouncyCastle::Math::EC::Rfc8032::Ed25519_Algorithm;
            #[cfg(feature = "Org+BouncyCastle+Math+EC+Rfc8032+Ed25519+PointAccum")]
            pub PointAccum = crate::Org::BouncyCastle::Math::EC::Rfc8032::Ed25519_PointAccum;
            #[cfg(feature = "Org+BouncyCastle+Math+EC+Rfc8032+Ed25519+PointExt")]
            pub PointExt = crate::Org::BouncyCastle::Math::EC::Rfc8032::Ed25519_PointExt;
            #[cfg(feature = "Org+BouncyCastle+Math+EC+Rfc8032+Ed25519+PointPrecomp")]
            pub PointPrecomp = crate::Org::BouncyCastle::Math::EC::Rfc8032::Ed25519_PointPrecomp;
        }
        methods {
            static fn CalculateS(r: __il::Gc<__il::Il2CppArray<u8>>, k: __il::Gc<__il::Il2CppArray<u8>>, s: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn CheckContextVar(ctx: __il::Gc<__il::Il2CppArray<u8>>, phflag: u8) -> bool;
            static fn CheckPointVar(p: __il::Gc<__il::Il2CppArray<u8>>) -> bool;
            static fn CheckPoint_Il2CppArray1(x: __il::Gc<__il::Il2CppArray<i32>>, y: __il::Gc<__il::Il2CppArray<i32>>, z: __il::Gc<__il::Il2CppArray<i32>>) -> i32 = "CheckPoint";
            static fn CheckPoint_Il2CppArray_Il2CppArray0(x: __il::Gc<__il::Il2CppArray<i32>>, y: __il::Gc<__il::Il2CppArray<i32>>) -> i32 = "CheckPoint";
            static fn CheckScalarVar(s: __il::Gc<__il::Il2CppArray<u8>>) -> bool;
            static fn CreateDigest() -> __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>;
            static fn CreatePrehash() -> __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>;
            static fn Decode24(bs: __il::Gc<__il::Il2CppArray<u8>>, off: i32) -> u32;
            static fn Decode32_Il2CppArray_i32_0(bs: __il::Gc<__il::Il2CppArray<u8>>, off: i32) -> u32 = "Decode32";
            static fn Decode32_Il2CppArray_i32_i32_1(bs: __il::Gc<__il::Il2CppArray<u8>>, bsOff: i32, n: __il::Gc<__il::Il2CppArray<u32>>, nOff: i32, nLen: i32) = "Decode32";
            static fn DecodePointVar(p: __il::Gc<__il::Il2CppArray<u8>>, pOff: i32, negate: bool, r: __il::Gc<crate::Org::BouncyCastle::Math::EC::Rfc8032::Ed25519_PointExt>) -> bool;
            static fn DecodeScalar(k: __il::Gc<__il::Il2CppArray<u8>>, kOff: i32, n: __il::Gc<__il::Il2CppArray<u32>>);
            static fn Dom2(d: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, phflag: u8, ctx: __il::Gc<__il::Il2CppArray<u8>>);
            static fn Encode24(n: u32, bs: __il::Gc<__il::Il2CppArray<u8>>, off: i32);
            static fn Encode32(n: u32, bs: __il::Gc<__il::Il2CppArray<u8>>, off: i32);
            static fn Encode56(n: u64, bs: __il::Gc<__il::Il2CppArray<u8>>, off: i32);
            static fn EncodePoint(p: __il::Gc<crate::Org::BouncyCastle::Math::EC::Rfc8032::Ed25519_PointAccum>, r: __il::Gc<__il::Il2CppArray<u8>>, rOff: i32) -> i32;
            static fn GeneratePrivateKey(random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>, k: __il::Gc<__il::Il2CppArray<u8>>);
            static fn GeneratePublicKey(sk: __il::Gc<__il::Il2CppArray<u8>>, skOff: i32, pk: __il::Gc<__il::Il2CppArray<u8>>, pkOff: i32);
            static fn GetWnafVar(n: __il::Gc<__il::Il2CppArray<u32>>, width: i32) -> __il::Gc<__il::Il2CppArray<i8>>;
            static fn ImplSign_IDigest_Il2CppArray_Il2CppArray_i32_Il2CppArray_u8_Il2CppArray_i32_Il2CppArray_i32_0(d: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, h: __il::Gc<__il::Il2CppArray<u8>>, s: __il::Gc<__il::Il2CppArray<u8>>, pk: __il::Gc<__il::Il2CppArray<u8>>, pkOff: i32, ctx: __il::Gc<__il::Il2CppArray<u8>>, phflag: u8, m: __il::Gc<__il::Il2CppArray<u8>>, mOff: i32, mLen: i32, sig: __il::Gc<__il::Il2CppArray<u8>>, sigOff: i32) = "ImplSign";
            static fn ImplSign_Il2CppArray_i32_i32_Il2CppArray_u8_Il2CppArray_i32_Il2CppArray_i32_2(sk: __il::Gc<__il::Il2CppArray<u8>>, skOff: i32, pk: __il::Gc<__il::Il2CppArray<u8>>, pkOff: i32, ctx: __il::Gc<__il::Il2CppArray<u8>>, phflag: u8, m: __il::Gc<__il::Il2CppArray<u8>>, mOff: i32, mLen: i32, sig: __il::Gc<__il::Il2CppArray<u8>>, sigOff: i32) = "ImplSign";
            static fn ImplSign_Il2CppArray_i32_u8_Il2CppArray_i32_i32_Il2CppArray1(sk: __il::Gc<__il::Il2CppArray<u8>>, skOff: i32, ctx: __il::Gc<__il::Il2CppArray<u8>>, phflag: u8, m: __il::Gc<__il::Il2CppArray<u8>>, mOff: i32, mLen: i32, sig: __il::Gc<__il::Il2CppArray<u8>>, sigOff: i32) = "ImplSign";
            static fn ImplVerify(sig: __il::Gc<__il::Il2CppArray<u8>>, sigOff: i32, pk: __il::Gc<__il::Il2CppArray<u8>>, pkOff: i32, ctx: __il::Gc<__il::Il2CppArray<u8>>, phflag: u8, m: __il::Gc<__il::Il2CppArray<u8>>, mOff: i32, mLen: i32) -> bool;
            ctor fn New();
            static fn PointAddPrecomp(p: __il::Gc<crate::Org::BouncyCastle::Math::EC::Rfc8032::Ed25519_PointPrecomp>, r: __il::Gc<crate::Org::BouncyCastle::Math::EC::Rfc8032::Ed25519_PointAccum>);
            static fn PointAddVar_Ed25519_PointAccum0(negate: bool, p: __il::Gc<crate::Org::BouncyCastle::Math::EC::Rfc8032::Ed25519_PointExt>, r: __il::Gc<crate::Org::BouncyCastle::Math::EC::Rfc8032::Ed25519_PointAccum>) = "PointAddVar";
            static fn PointAddVar_Ed25519_PointExt_Ed25519_PointExt1(negate: bool, p: __il::Gc<crate::Org::BouncyCastle::Math::EC::Rfc8032::Ed25519_PointExt>, q: __il::Gc<crate::Org::BouncyCastle::Math::EC::Rfc8032::Ed25519_PointExt>, r: __il::Gc<crate::Org::BouncyCastle::Math::EC::Rfc8032::Ed25519_PointExt>) = "PointAddVar";
            static fn PointCopy_Ed25519_PointAccum0(p: __il::Gc<crate::Org::BouncyCastle::Math::EC::Rfc8032::Ed25519_PointAccum>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::Rfc8032::Ed25519_PointExt> = "PointCopy";
            static fn PointCopy_Ed25519_PointExt1(p: __il::Gc<crate::Org::BouncyCastle::Math::EC::Rfc8032::Ed25519_PointExt>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::Rfc8032::Ed25519_PointExt> = "PointCopy";
            static fn PointDouble(r: __il::Gc<crate::Org::BouncyCastle::Math::EC::Rfc8032::Ed25519_PointAccum>);
            static fn PointExtendXY_Ed25519_PointAccum0(p: __il::Gc<crate::Org::BouncyCastle::Math::EC::Rfc8032::Ed25519_PointAccum>) = "PointExtendXY";
            static fn PointExtendXY_Ed25519_PointExt1(p: __il::Gc<crate::Org::BouncyCastle::Math::EC::Rfc8032::Ed25519_PointExt>) = "PointExtendXY";
            static fn PointLookup(block: i32, index: i32, p: __il::Gc<crate::Org::BouncyCastle::Math::EC::Rfc8032::Ed25519_PointPrecomp>);
            static fn PointPrecompVar(p: __il::Gc<crate::Org::BouncyCastle::Math::EC::Rfc8032::Ed25519_PointExt>, count: i32) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::EC::Rfc8032::Ed25519_PointExt>>>;
            static fn PointSetNeutral_Ed25519_PointAccum0(p: __il::Gc<crate::Org::BouncyCastle::Math::EC::Rfc8032::Ed25519_PointAccum>) = "PointSetNeutral";
            static fn PointSetNeutral_Ed25519_PointExt1(p: __il::Gc<crate::Org::BouncyCastle::Math::EC::Rfc8032::Ed25519_PointExt>) = "PointSetNeutral";
            static fn Precompute();
            static fn PruneScalar(n: __il::Gc<__il::Il2CppArray<u8>>, nOff: i32, r: __il::Gc<__il::Il2CppArray<u8>>);
            static fn ReduceScalar(n: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn ScalarMultBase(k: __il::Gc<__il::Il2CppArray<u8>>, r: __il::Gc<crate::Org::BouncyCastle::Math::EC::Rfc8032::Ed25519_PointAccum>);
            static fn ScalarMultBaseEncoded(k: __il::Gc<__il::Il2CppArray<u8>>, r: __il::Gc<__il::Il2CppArray<u8>>, rOff: i32);
            static fn ScalarMultBaseYZ(k: __il::Gc<__il::Il2CppArray<u8>>, kOff: i32, y: __il::Gc<__il::Il2CppArray<i32>>, z: __il::Gc<__il::Il2CppArray<i32>>);
            static fn ScalarMultStrausVar(nb: __il::Gc<__il::Il2CppArray<u32>>, np: __il::Gc<__il::Il2CppArray<u32>>, p: __il::Gc<crate::Org::BouncyCastle::Math::EC::Rfc8032::Ed25519_PointExt>, r: __il::Gc<crate::Org::BouncyCastle::Math::EC::Rfc8032::Ed25519_PointAccum>);
            static fn SignPrehash_IDigest_Il2CppArray_i32_2(sk: __il::Gc<__il::Il2CppArray<u8>>, skOff: i32, ctx: __il::Gc<__il::Il2CppArray<u8>>, ph: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, sig: __il::Gc<__il::Il2CppArray<u8>>, sigOff: i32) = "SignPrehash";
            static fn SignPrehash_Il2CppArray_i32_Il2CppArray_i32_0(sk: __il::Gc<__il::Il2CppArray<u8>>, skOff: i32, ctx: __il::Gc<__il::Il2CppArray<u8>>, ph: __il::Gc<__il::Il2CppArray<u8>>, phOff: i32, sig: __il::Gc<__il::Il2CppArray<u8>>, sigOff: i32) = "SignPrehash";
            static fn SignPrehash_i32_Il2CppArray_IDigest_Il2CppArray_i32_3(sk: __il::Gc<__il::Il2CppArray<u8>>, skOff: i32, pk: __il::Gc<__il::Il2CppArray<u8>>, pkOff: i32, ctx: __il::Gc<__il::Il2CppArray<u8>>, ph: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, sig: __il::Gc<__il::Il2CppArray<u8>>, sigOff: i32) = "SignPrehash";
            static fn SignPrehash_i32_Il2CppArray_Il2CppArray_i32_Il2CppArray_i32_1(sk: __il::Gc<__il::Il2CppArray<u8>>, skOff: i32, pk: __il::Gc<__il::Il2CppArray<u8>>, pkOff: i32, ctx: __il::Gc<__il::Il2CppArray<u8>>, ph: __il::Gc<__il::Il2CppArray<u8>>, phOff: i32, sig: __il::Gc<__il::Il2CppArray<u8>>, sigOff: i32) = "SignPrehash";
            static fn Sign_Il2CppArray_i32_i32_Il2CppArray_i32_2(sk: __il::Gc<__il::Il2CppArray<u8>>, skOff: i32, ctx: __il::Gc<__il::Il2CppArray<u8>>, m: __il::Gc<__il::Il2CppArray<u8>>, mOff: i32, mLen: i32, sig: __il::Gc<__il::Il2CppArray<u8>>, sigOff: i32) = "Sign";
            static fn Sign_i32_Il2CppArray_Il2CppArray_i32_i32_Il2CppArray_i32_3(sk: __il::Gc<__il::Il2CppArray<u8>>, skOff: i32, pk: __il::Gc<__il::Il2CppArray<u8>>, pkOff: i32, ctx: __il::Gc<__il::Il2CppArray<u8>>, m: __il::Gc<__il::Il2CppArray<u8>>, mOff: i32, mLen: i32, sig: __il::Gc<__il::Il2CppArray<u8>>, sigOff: i32) = "Sign";
            static fn Sign_i32_Il2CppArray_i32_i32_Il2CppArray_i32_1(sk: __il::Gc<__il::Il2CppArray<u8>>, skOff: i32, pk: __il::Gc<__il::Il2CppArray<u8>>, pkOff: i32, m: __il::Gc<__il::Il2CppArray<u8>>, mOff: i32, mLen: i32, sig: __il::Gc<__il::Il2CppArray<u8>>, sigOff: i32) = "Sign";
            static fn Sign_i32_i32_Il2CppArray_i32_0(sk: __il::Gc<__il::Il2CppArray<u8>>, skOff: i32, m: __il::Gc<__il::Il2CppArray<u8>>, mOff: i32, mLen: i32, sig: __il::Gc<__il::Il2CppArray<u8>>, sigOff: i32) = "Sign";
            static fn VerifyPrehash_IDigest1(sig: __il::Gc<__il::Il2CppArray<u8>>, sigOff: i32, pk: __il::Gc<__il::Il2CppArray<u8>>, pkOff: i32, ctx: __il::Gc<__il::Il2CppArray<u8>>, ph: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>) -> bool = "VerifyPrehash";
            static fn VerifyPrehash_Il2CppArray_i32_0(sig: __il::Gc<__il::Il2CppArray<u8>>, sigOff: i32, pk: __il::Gc<__il::Il2CppArray<u8>>, pkOff: i32, ctx: __il::Gc<__il::Il2CppArray<u8>>, ph: __il::Gc<__il::Il2CppArray<u8>>, phOff: i32) -> bool = "VerifyPrehash";
            static fn Verify_Il2CppArray_i32_1(sig: __il::Gc<__il::Il2CppArray<u8>>, sigOff: i32, pk: __il::Gc<__il::Il2CppArray<u8>>, pkOff: i32, ctx: __il::Gc<__il::Il2CppArray<u8>>, m: __il::Gc<__il::Il2CppArray<u8>>, mOff: i32, mLen: i32) -> bool = "Verify";
            static fn Verify_i32_0(sig: __il::Gc<__il::Il2CppArray<u8>>, sigOff: i32, pk: __il::Gc<__il::Il2CppArray<u8>>, pkOff: i32, m: __il::Gc<__il::Il2CppArray<u8>>, mOff: i32, mLen: i32) -> bool = "Verify";
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+Rfc8032+Ed25519+Algorithm")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC.Rfc8032", "Ed25519/Algorithm")]
    enum Ed25519_Algorithm: i32 {
        Ed25519 = 0i32,
        Ed25519ctx = 1i32,
        Ed25519ph = 2i32,
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+Rfc8032+Ed25519+PointAccum")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC.Rfc8032", "Ed25519/PointAccum", feature = "Org+BouncyCastle+Math+EC+Rfc8032+Ed25519+PointAccum")]
    class Ed25519_PointAccum: __il::Il2CppObject {
        fields {
            pub x: __il::Gc<__il::Il2CppArray<i32>>,
            pub y: __il::Gc<__il::Il2CppArray<i32>>,
            pub z: __il::Gc<__il::Il2CppArray<i32>>,
            pub u: __il::Gc<__il::Il2CppArray<i32>>,
            pub v: __il::Gc<__il::Il2CppArray<i32>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+Rfc8032+Ed25519+PointExt")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC.Rfc8032", "Ed25519/PointExt", feature = "Org+BouncyCastle+Math+EC+Rfc8032+Ed25519+PointExt")]
    class Ed25519_PointExt: __il::Il2CppObject {
        fields {
            pub x: __il::Gc<__il::Il2CppArray<i32>>,
            pub y: __il::Gc<__il::Il2CppArray<i32>>,
            pub z: __il::Gc<__il::Il2CppArray<i32>>,
            pub t: __il::Gc<__il::Il2CppArray<i32>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+Rfc8032+Ed25519+PointPrecomp")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC.Rfc8032", "Ed25519/PointPrecomp", feature = "Org+BouncyCastle+Math+EC+Rfc8032+Ed25519+PointPrecomp")]
    class Ed25519_PointPrecomp: __il::Il2CppObject {
        fields {
            pub ypx_h: __il::Gc<__il::Il2CppArray<i32>>,
            pub ymx_h: __il::Gc<__il::Il2CppArray<i32>>,
            pub xyd: __il::Gc<__il::Il2CppArray<i32>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
