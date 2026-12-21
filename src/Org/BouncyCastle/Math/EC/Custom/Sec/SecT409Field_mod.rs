use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+Custom+Sec+SecT409Field")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC.Custom.Sec", "SecT409Field", feature = "Org+BouncyCastle+Math+EC+Custom+Sec+SecT409Field")]
    class SecT409Field: __il::Il2CppObject {
        consts {
            M25: u64 = 33554431u64;
            M59: u64 = 576460752303423487u64;
        }
        methods {
            static fn Add(x: __il::Gc<__il::Il2CppArray<u64>>, y: __il::Gc<__il::Il2CppArray<u64>>, z: __il::Gc<__il::Il2CppArray<u64>>);
            static fn AddExt(xx: __il::Gc<__il::Il2CppArray<u64>>, yy: __il::Gc<__il::Il2CppArray<u64>>, zz: __il::Gc<__il::Il2CppArray<u64>>);
            static fn AddOne(x: __il::Gc<__il::Il2CppArray<u64>>, z: __il::Gc<__il::Il2CppArray<u64>>);
            static fn AddTo(x: __il::Gc<__il::Il2CppArray<u64>>, z: __il::Gc<__il::Il2CppArray<u64>>);
            static fn FromBigInteger(x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<__il::Il2CppArray<u64>>;
            static fn HalfTrace(x: __il::Gc<__il::Il2CppArray<u64>>, z: __il::Gc<__il::Il2CppArray<u64>>);
            static fn ImplCompactExt(zz: __il::Gc<__il::Il2CppArray<u64>>);
            static fn ImplExpand(x: __il::Gc<__il::Il2CppArray<u64>>, z: __il::Gc<__il::Il2CppArray<u64>>);
            static fn ImplMultiply(x: __il::Gc<__il::Il2CppArray<u64>>, y: __il::Gc<__il::Il2CppArray<u64>>, zz: __il::Gc<__il::Il2CppArray<u64>>);
            static fn ImplMulwAcc(xs: __il::Gc<__il::Il2CppArray<u64>>, y: u64, z: __il::Gc<__il::Il2CppArray<u64>>, zOff: i32);
            static fn ImplSquare(x: __il::Gc<__il::Il2CppArray<u64>>, zz: __il::Gc<__il::Il2CppArray<u64>>);
            static fn Invert(x: __il::Gc<__il::Il2CppArray<u64>>, z: __il::Gc<__il::Il2CppArray<u64>>);
            static fn Multiply(x: __il::Gc<__il::Il2CppArray<u64>>, y: __il::Gc<__il::Il2CppArray<u64>>, z: __il::Gc<__il::Il2CppArray<u64>>);
            static fn MultiplyAddToExt(x: __il::Gc<__il::Il2CppArray<u64>>, y: __il::Gc<__il::Il2CppArray<u64>>, zz: __il::Gc<__il::Il2CppArray<u64>>);
            ctor fn New();
            static fn Reduce(xx: __il::Gc<__il::Il2CppArray<u64>>, z: __il::Gc<__il::Il2CppArray<u64>>);
            static fn Reduce39(z: __il::Gc<__il::Il2CppArray<u64>>, zOff: i32);
            static fn Sqrt(x: __il::Gc<__il::Il2CppArray<u64>>, z: __il::Gc<__il::Il2CppArray<u64>>);
            static fn Square(x: __il::Gc<__il::Il2CppArray<u64>>, z: __il::Gc<__il::Il2CppArray<u64>>);
            static fn SquareAddToExt(x: __il::Gc<__il::Il2CppArray<u64>>, zz: __il::Gc<__il::Il2CppArray<u64>>);
            static fn SquareN(x: __il::Gc<__il::Il2CppArray<u64>>, n: i32, z: __il::Gc<__il::Il2CppArray<u64>>);
            static fn Trace(x: __il::Gc<__il::Il2CppArray<u64>>) -> u32;
            inst fn _ctor() = ".ctor";
        }
    }
}
