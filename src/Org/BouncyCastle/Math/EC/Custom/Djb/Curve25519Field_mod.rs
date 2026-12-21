use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+Custom+Djb+Curve25519Field")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC.Custom.Djb", "Curve25519Field", feature = "Org+BouncyCastle+Math+EC+Custom+Djb+Curve25519Field")]
    class Curve25519Field: __il::Il2CppObject {
        consts {
            P7: u32 = 2147483647u32;
            PInv: u32 = 19u32;
        }
        methods {
            static fn Add(x: __il::Gc<__il::Il2CppArray<u32>>, y: __il::Gc<__il::Il2CppArray<u32>>, z: __il::Gc<__il::Il2CppArray<u32>>);
            static fn AddExt(xx: __il::Gc<__il::Il2CppArray<u32>>, yy: __il::Gc<__il::Il2CppArray<u32>>, zz: __il::Gc<__il::Il2CppArray<u32>>);
            static fn AddOne(x: __il::Gc<__il::Il2CppArray<u32>>, z: __il::Gc<__il::Il2CppArray<u32>>);
            static fn AddPExtTo(zz: __il::Gc<__il::Il2CppArray<u32>>) -> u32;
            static fn AddPTo(z: __il::Gc<__il::Il2CppArray<u32>>) -> u32;
            static fn FromBigInteger(x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<__il::Il2CppArray<u32>>;
            static fn Half(x: __il::Gc<__il::Il2CppArray<u32>>, z: __il::Gc<__il::Il2CppArray<u32>>);
            static fn Inv(x: __il::Gc<__il::Il2CppArray<u32>>, z: __il::Gc<__il::Il2CppArray<u32>>);
            static fn IsZero(x: __il::Gc<__il::Il2CppArray<u32>>) -> i32;
            static fn Multiply(x: __il::Gc<__il::Il2CppArray<u32>>, y: __il::Gc<__il::Il2CppArray<u32>>, z: __il::Gc<__il::Il2CppArray<u32>>);
            static fn MultiplyAddToExt(x: __il::Gc<__il::Il2CppArray<u32>>, y: __il::Gc<__il::Il2CppArray<u32>>, zz: __il::Gc<__il::Il2CppArray<u32>>);
            static fn Negate(x: __il::Gc<__il::Il2CppArray<u32>>, z: __il::Gc<__il::Il2CppArray<u32>>);
            ctor fn New();
            static fn Random(r: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>, z: __il::Gc<__il::Il2CppArray<u32>>);
            static fn RandomMult(r: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>, z: __il::Gc<__il::Il2CppArray<u32>>);
            static fn Reduce(xx: __il::Gc<__il::Il2CppArray<u32>>, z: __il::Gc<__il::Il2CppArray<u32>>);
            static fn Reduce27(x: u32, z: __il::Gc<__il::Il2CppArray<u32>>);
            static fn Square(x: __il::Gc<__il::Il2CppArray<u32>>, z: __il::Gc<__il::Il2CppArray<u32>>);
            static fn SquareN(x: __il::Gc<__il::Il2CppArray<u32>>, n: i32, z: __il::Gc<__il::Il2CppArray<u32>>);
            static fn SubPExtFrom(zz: __il::Gc<__il::Il2CppArray<u32>>) -> i32;
            static fn SubPFrom(z: __il::Gc<__il::Il2CppArray<u32>>) -> i32;
            static fn Subtract(x: __il::Gc<__il::Il2CppArray<u32>>, y: __il::Gc<__il::Il2CppArray<u32>>, z: __il::Gc<__il::Il2CppArray<u32>>);
            static fn SubtractExt(xx: __il::Gc<__il::Il2CppArray<u32>>, yy: __il::Gc<__il::Il2CppArray<u32>>, zz: __il::Gc<__il::Il2CppArray<u32>>);
            static fn Twice(x: __il::Gc<__il::Il2CppArray<u32>>, z: __il::Gc<__il::Il2CppArray<u32>>);
            inst fn _ctor() = ".ctor";
        }
    }
}
