use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+Rfc7748+X448")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC.Rfc7748", "X448", feature = "Org+BouncyCastle+Math+EC+Rfc7748+X448")]
    class X448: __il::Il2CppObject, contract = X448_Methods {
        consts {
            C_A: u32 = 156326u32;
            C_A24: u32 = 39082u32;
            PointSize: i32 = 56i32;
            ScalarSize: i32 = 56i32;
        }
        methods {
            static fn CalculateAgreement(k: __il::Gc<__il::Il2CppArray<u8>>, kOff: i32, u: __il::Gc<__il::Il2CppArray<u8>>, uOff: i32, r: __il::Gc<__il::Il2CppArray<u8>>, rOff: i32) -> bool;
            static fn Decode32(bs: __il::Gc<__il::Il2CppArray<u8>>, off: i32) -> u32;
            static fn DecodeScalar(k: __il::Gc<__il::Il2CppArray<u8>>, kOff: i32, n: __il::Gc<__il::Il2CppArray<u32>>);
            static fn GeneratePrivateKey(random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>, k: __il::Gc<__il::Il2CppArray<u8>>);
            static fn GeneratePublicKey(k: __il::Gc<__il::Il2CppArray<u8>>, kOff: i32, r: __il::Gc<__il::Il2CppArray<u8>>, rOff: i32);
            ctor fn New();
            static fn PointDouble(x: __il::Gc<__il::Il2CppArray<u32>>, z: __il::Gc<__il::Il2CppArray<u32>>);
            static fn Precompute();
            static fn ScalarMult(k: __il::Gc<__il::Il2CppArray<u8>>, kOff: i32, u: __il::Gc<__il::Il2CppArray<u8>>, uOff: i32, r: __il::Gc<__il::Il2CppArray<u8>>, rOff: i32);
            static fn ScalarMultBase(k: __il::Gc<__il::Il2CppArray<u8>>, kOff: i32, r: __il::Gc<__il::Il2CppArray<u8>>, rOff: i32);
            inst fn _ctor() = ".ctor";
        }
    }
}
