use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+Rfc7748+X448Field")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC.Rfc7748", "X448Field", feature = "Org+BouncyCastle+Math+EC+Rfc7748+X448Field")]
    class X448Field: __il::Il2CppObject, contract = X448Field_Methods {
        consts {
            M28: u32 = 268435455u32;
            Size: i32 = 16i32;
        }
        methods {
            static fn Add(x: __il::Gc<__il::Il2CppArray<u32>>, y: __il::Gc<__il::Il2CppArray<u32>>, z: __il::Gc<__il::Il2CppArray<u32>>);
            static fn AddOne_Il2CppArray0(z: __il::Gc<__il::Il2CppArray<u32>>) = "AddOne";
            static fn AddOne_i32_1(z: __il::Gc<__il::Il2CppArray<u32>>, zOff: i32) = "AddOne";
            static fn CMov(cond: i32, x: __il::Gc<__il::Il2CppArray<u32>>, xOff: i32, z: __il::Gc<__il::Il2CppArray<u32>>, zOff: i32);
            static fn CNegate(negate: i32, z: __il::Gc<__il::Il2CppArray<u32>>);
            static fn CSwap(swap: i32, a: __il::Gc<__il::Il2CppArray<u32>>, b: __il::Gc<__il::Il2CppArray<u32>>);
            static fn Carry(z: __il::Gc<__il::Il2CppArray<u32>>);
            static fn Copy(x: __il::Gc<__il::Il2CppArray<u32>>, xOff: i32, z: __il::Gc<__il::Il2CppArray<u32>>, zOff: i32);
            static fn Create() -> __il::Gc<__il::Il2CppArray<u32>>;
            static fn Decode(x: __il::Gc<__il::Il2CppArray<u8>>, xOff: i32, z: __il::Gc<__il::Il2CppArray<u32>>);
            static fn Decode24(bs: __il::Gc<__il::Il2CppArray<u8>>, off: i32) -> u32;
            static fn Decode32(bs: __il::Gc<__il::Il2CppArray<u8>>, off: i32) -> u32;
            static fn Decode56(bs: __il::Gc<__il::Il2CppArray<u8>>, off: i32, z: __il::Gc<__il::Il2CppArray<u32>>, zOff: i32);
            static fn Encode(x: __il::Gc<__il::Il2CppArray<u32>>, z: __il::Gc<__il::Il2CppArray<u8>>, zOff: i32);
            static fn Encode24(n: u32, bs: __il::Gc<__il::Il2CppArray<u8>>, off: i32);
            static fn Encode32(n: u32, bs: __il::Gc<__il::Il2CppArray<u8>>, off: i32);
            static fn Encode56(x: __il::Gc<__il::Il2CppArray<u32>>, xOff: i32, bs: __il::Gc<__il::Il2CppArray<u8>>, off: i32);
            static fn Inv(x: __il::Gc<__il::Il2CppArray<u32>>, z: __il::Gc<__il::Il2CppArray<u32>>);
            static fn IsZero(x: __il::Gc<__il::Il2CppArray<u32>>) -> i32;
            static fn IsZeroVar(x: __il::Gc<__il::Il2CppArray<u32>>) -> bool;
            static fn Mul_Il2CppArray1(x: __il::Gc<__il::Il2CppArray<u32>>, y: __il::Gc<__il::Il2CppArray<u32>>, z: __il::Gc<__il::Il2CppArray<u32>>) = "Mul";
            static fn Mul_u32_0(x: __il::Gc<__il::Il2CppArray<u32>>, y: u32, z: __il::Gc<__il::Il2CppArray<u32>>) = "Mul";
            static fn Negate(x: __il::Gc<__il::Il2CppArray<u32>>, z: __il::Gc<__il::Il2CppArray<u32>>);
            ctor fn New();
            static fn Normalize(z: __il::Gc<__il::Il2CppArray<u32>>);
            static fn One(z: __il::Gc<__il::Il2CppArray<u32>>);
            static fn PowPm3d4(x: __il::Gc<__il::Il2CppArray<u32>>, z: __il::Gc<__il::Il2CppArray<u32>>);
            static fn Reduce(z: __il::Gc<__il::Il2CppArray<u32>>, x: i32);
            static fn Sqr_Il2CppArray0(x: __il::Gc<__il::Il2CppArray<u32>>, z: __il::Gc<__il::Il2CppArray<u32>>) = "Sqr";
            static fn Sqr_i32_Il2CppArray1(x: __il::Gc<__il::Il2CppArray<u32>>, n: i32, z: __il::Gc<__il::Il2CppArray<u32>>) = "Sqr";
            static fn SqrtRatioVar(u: __il::Gc<__il::Il2CppArray<u32>>, v: __il::Gc<__il::Il2CppArray<u32>>, z: __il::Gc<__il::Il2CppArray<u32>>) -> bool;
            static fn Sub(x: __il::Gc<__il::Il2CppArray<u32>>, y: __il::Gc<__il::Il2CppArray<u32>>, z: __il::Gc<__il::Il2CppArray<u32>>);
            static fn SubOne(z: __il::Gc<__il::Il2CppArray<u32>>);
            static fn Zero(z: __il::Gc<__il::Il2CppArray<u32>>);
            inst fn _ctor() = ".ctor";
        }
    }
}
