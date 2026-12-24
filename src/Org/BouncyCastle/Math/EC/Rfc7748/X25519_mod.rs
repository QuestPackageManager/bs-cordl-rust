use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+Rfc7748+X25519")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC.Rfc7748", "X25519", feature = "Org+BouncyCastle+Math+EC+Rfc7748+X25519")]
    class X25519: __il::Il2CppObject, contract = X25519_Methods {
        consts {
            C_A: i32 = 486662i32;
            C_A24: i32 = 121666i32;
            PointSize: i32 = 32i32;
            ScalarSize: i32 = 32i32;
        }
        methods {
            static fn CalculateAgreement(k: __il::Gc<__il::Il2CppArray<u8>>, kOff: i32, u: __il::Gc<__il::Il2CppArray<u8>>, uOff: i32, r: __il::Gc<__il::Il2CppArray<u8>>, rOff: i32) -> bool;
            static fn Decode32(bs: __il::Gc<__il::Il2CppArray<u8>>, off: i32) -> u32;
            static fn DecodeScalar(k: __il::Gc<__il::Il2CppArray<u8>>, kOff: i32, n: __il::Gc<__il::Il2CppArray<u32>>);
            static fn GeneratePrivateKey(random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>, k: __il::Gc<__il::Il2CppArray<u8>>);
            static fn GeneratePublicKey(k: __il::Gc<__il::Il2CppArray<u8>>, kOff: i32, r: __il::Gc<__il::Il2CppArray<u8>>, rOff: i32);
            ctor fn New();
            static fn PointDouble(x: __il::Gc<__il::Il2CppArray<i32>>, z: __il::Gc<__il::Il2CppArray<i32>>);
            static fn Precompute();
            static fn ScalarMult(k: __il::Gc<__il::Il2CppArray<u8>>, kOff: i32, u: __il::Gc<__il::Il2CppArray<u8>>, uOff: i32, r: __il::Gc<__il::Il2CppArray<u8>>, rOff: i32);
            static fn ScalarMultBase(k: __il::Gc<__il::Il2CppArray<u8>>, kOff: i32, r: __il::Gc<__il::Il2CppArray<u8>>, rOff: i32);
            inst fn _ctor() = ".ctor";
        }
    }
}
