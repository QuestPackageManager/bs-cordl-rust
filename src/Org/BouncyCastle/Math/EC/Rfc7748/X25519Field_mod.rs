use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+Rfc7748+X25519Field")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC.Rfc7748", "X25519Field", feature = "Org+BouncyCastle+Math+EC+Rfc7748+X25519Field")]
    class X25519Field: __il::Il2CppObject, contract = X25519Field_Methods {
        consts {
            M24: i32 = 16777215i32;
            M25: i32 = 33554431i32;
            M26: i32 = 67108863i32;
            Size: i32 = 10i32;
        }
        methods {
            static fn Add(x: __il::Gc<__il::Il2CppArray<i32>>, y: __il::Gc<__il::Il2CppArray<i32>>, z: __il::Gc<__il::Il2CppArray<i32>>);
            static fn AddOne_Il2CppArray0(z: __il::Gc<__il::Il2CppArray<i32>>) = "AddOne";
            static fn AddOne_i32_1(z: __il::Gc<__il::Il2CppArray<i32>>, zOff: i32) = "AddOne";
            static fn Apm(x: __il::Gc<__il::Il2CppArray<i32>>, y: __il::Gc<__il::Il2CppArray<i32>>, zp: __il::Gc<__il::Il2CppArray<i32>>, zm: __il::Gc<__il::Il2CppArray<i32>>);
            static fn CMov(cond: i32, x: __il::Gc<__il::Il2CppArray<i32>>, xOff: i32, z: __il::Gc<__il::Il2CppArray<i32>>, zOff: i32);
            static fn CNegate(negate: i32, z: __il::Gc<__il::Il2CppArray<i32>>);
            static fn CSwap(swap: i32, a: __il::Gc<__il::Il2CppArray<i32>>, b: __il::Gc<__il::Il2CppArray<i32>>);
            static fn Carry(z: __il::Gc<__il::Il2CppArray<i32>>);
            static fn Copy(x: __il::Gc<__il::Il2CppArray<i32>>, xOff: i32, z: __il::Gc<__il::Il2CppArray<i32>>, zOff: i32);
            static fn Create() -> __il::Gc<__il::Il2CppArray<i32>>;
            static fn CreateTable(n: i32) -> __il::Gc<__il::Il2CppArray<i32>>;
            static fn Decode(x: __il::Gc<__il::Il2CppArray<u8>>, xOff: i32, z: __il::Gc<__il::Il2CppArray<i32>>);
            static fn Decode128(bs: __il::Gc<__il::Il2CppArray<u8>>, off: i32, z: __il::Gc<__il::Il2CppArray<i32>>, zOff: i32);
            static fn Decode32(bs: __il::Gc<__il::Il2CppArray<u8>>, off: i32) -> u32;
            static fn Encode(x: __il::Gc<__il::Il2CppArray<i32>>, z: __il::Gc<__il::Il2CppArray<u8>>, zOff: i32);
            static fn Encode128(x: __il::Gc<__il::Il2CppArray<i32>>, xOff: i32, bs: __il::Gc<__il::Il2CppArray<u8>>, off: i32);
            static fn Encode32(n: u32, bs: __il::Gc<__il::Il2CppArray<u8>>, off: i32);
            static fn Inv(x: __il::Gc<__il::Il2CppArray<i32>>, z: __il::Gc<__il::Il2CppArray<i32>>);
            static fn IsZero(x: __il::Gc<__il::Il2CppArray<i32>>) -> i32;
            static fn IsZeroVar(x: __il::Gc<__il::Il2CppArray<i32>>) -> bool;
            static fn Mul_Il2CppArray1(x: __il::Gc<__il::Il2CppArray<i32>>, y: __il::Gc<__il::Il2CppArray<i32>>, z: __il::Gc<__il::Il2CppArray<i32>>) = "Mul";
            static fn Mul_i32_0(x: __il::Gc<__il::Il2CppArray<i32>>, y: i32, z: __il::Gc<__il::Il2CppArray<i32>>) = "Mul";
            static fn Negate(x: __il::Gc<__il::Il2CppArray<i32>>, z: __il::Gc<__il::Il2CppArray<i32>>);
            ctor fn New();
            static fn Normalize(z: __il::Gc<__il::Il2CppArray<i32>>);
            static fn One(z: __il::Gc<__il::Il2CppArray<i32>>);
            static fn PowPm5d8(x: __il::Gc<__il::Il2CppArray<i32>>, rx2: __il::Gc<__il::Il2CppArray<i32>>, rz: __il::Gc<__il::Il2CppArray<i32>>);
            static fn Reduce(z: __il::Gc<__il::Il2CppArray<i32>>, x: i32);
            static fn Sqr_Il2CppArray0(x: __il::Gc<__il::Il2CppArray<i32>>, z: __il::Gc<__il::Il2CppArray<i32>>) = "Sqr";
            static fn Sqr_i32_Il2CppArray1(x: __il::Gc<__il::Il2CppArray<i32>>, n: i32, z: __il::Gc<__il::Il2CppArray<i32>>) = "Sqr";
            static fn SqrtRatioVar(u: __il::Gc<__il::Il2CppArray<i32>>, v: __il::Gc<__il::Il2CppArray<i32>>, z: __il::Gc<__il::Il2CppArray<i32>>) -> bool;
            static fn Sub(x: __il::Gc<__il::Il2CppArray<i32>>, y: __il::Gc<__il::Il2CppArray<i32>>, z: __il::Gc<__il::Il2CppArray<i32>>);
            static fn SubOne(z: __il::Gc<__il::Il2CppArray<i32>>);
            static fn Zero(z: __il::Gc<__il::Il2CppArray<i32>>);
            inst fn _ctor() = ".ctor";
        }
    }
}
