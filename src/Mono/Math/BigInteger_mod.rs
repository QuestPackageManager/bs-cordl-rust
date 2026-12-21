use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Math+BigInteger")]
cordl_type! {
    #[il2cpp("Mono.Math", "BigInteger", feature = "Mono+Math+BigInteger")]
    class BigInteger: __il::Il2CppObject {
        fields {
            pub length: u32,
            pub data: __il::Gc<__il::Il2CppArray<u32>>,
        }
        types {
            #[cfg(feature = "Mono+Math+BigInteger+Kernel")]
            pub Kernel = crate::Mono::Math::BigInteger_Kernel;
            #[cfg(feature = "Mono+Math+BigInteger+ModulusRing")]
            pub ModulusRing = crate::Mono::Math::BigInteger_ModulusRing;
            #[cfg(feature = "Mono+Math+BigInteger+Sign")]
            pub Sign = crate::Mono::Math::BigInteger_Sign;
        }
        methods {
            inst fn BitCount() -> i32;
            inst fn Clear();
            virtual(0) fn Equals(o: __il::Gc<__il::Il2CppObject>) -> bool;
            static fn GeneratePseudoPrime(bits: i32) -> __il::Gc<crate::Mono::Math::BigInteger>;
            static fn GenerateRandom_RandomNumberGenerator0(bits: i32, rng: __il::Gc<crate::System::Security::Cryptography::RandomNumberGenerator>) -> __il::Gc<crate::Mono::Math::BigInteger> = "GenerateRandom";
            static fn GenerateRandom_i32_1(bits: i32) -> __il::Gc<crate::Mono::Math::BigInteger> = "GenerateRandom";
            inst fn GetBytes() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(2) fn GetHashCode() -> i32;
            inst fn Incr2();
            inst fn IsProbablePrime() -> bool;
            inst fn LowestSetBit() -> i32;
            inst fn ModInverse(modulus: __il::Gc<crate::Mono::Math::BigInteger>) -> __il::Gc<crate::Mono::Math::BigInteger>;
            inst fn ModPow(exp: __il::Gc<crate::Mono::Math::BigInteger>, n: __il::Gc<crate::Mono::Math::BigInteger>) -> __il::Gc<crate::Mono::Math::BigInteger>;
            ctor fn New_BigInteger1(bi: __il::Gc<crate::Mono::Math::BigInteger>);
            ctor fn New_BigInteger_Sign_u32_0(sign: crate::Mono::Math::BigInteger_Sign, len: u32);
            ctor fn New_BigInteger_u32_2(bi: __il::Gc<crate::Mono::Math::BigInteger>, len: u32);
            ctor fn New_Il2CppArray3(inData: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_u32_4(ui: u32);
            inst fn Normalize();
            inst fn Randomize_1() = "Randomize";
            inst fn Randomize_RandomNumberGenerator0(rng: __il::Gc<crate::System::Security::Cryptography::RandomNumberGenerator>) = "Randomize";
            inst fn SetBit__cordl_bool1(bitNum: u32, value: bool) = "SetBit";
            inst fn SetBit_u32_0(bitNum: u32) = "SetBit";
            inst fn TestBit_i32_1(bitNum: i32) -> bool = "TestBit";
            inst fn TestBit_u32_0(bitNum: u32) -> bool = "TestBit";
            virtual(3) fn ToString_2() -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_u32_0(radix: u32) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_u32_Il2CppString1(radix: u32, characterSet: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn _ctor_BigInteger1(bi: __il::Gc<crate::Mono::Math::BigInteger>) = ".ctor";
            inst fn _ctor_BigInteger_Sign_u32_0(sign: crate::Mono::Math::BigInteger_Sign, len: u32) = ".ctor";
            inst fn _ctor_BigInteger_u32_2(bi: __il::Gc<crate::Mono::Math::BigInteger>, len: u32) = ".ctor";
            inst fn _ctor_Il2CppArray3(inData: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_u32_4(ui: u32) = ".ctor";
            static fn get_Rng() -> __il::Gc<crate::System::Security::Cryptography::RandomNumberGenerator>;
            static fn op_Division(bi1: __il::Gc<crate::Mono::Math::BigInteger>, bi2: __il::Gc<crate::Mono::Math::BigInteger>) -> __il::Gc<crate::Mono::Math::BigInteger>;
            static fn op_Equality_BigInteger1(bi1: __il::Gc<crate::Mono::Math::BigInteger>, bi2: __il::Gc<crate::Mono::Math::BigInteger>) -> bool = "op_Equality";
            static fn op_Equality_u32_0(bi1: __il::Gc<crate::Mono::Math::BigInteger>, ui: u32) -> bool = "op_Equality";
            static fn op_GreaterThan(bi1: __il::Gc<crate::Mono::Math::BigInteger>, bi2: __il::Gc<crate::Mono::Math::BigInteger>) -> bool;
            static fn op_GreaterThanOrEqual(bi1: __il::Gc<crate::Mono::Math::BigInteger>, bi2: __il::Gc<crate::Mono::Math::BigInteger>) -> bool;
            static fn op_Implicit_i32_1(value: i32) -> __il::Gc<crate::Mono::Math::BigInteger> = "op_Implicit";
            static fn op_Implicit_u32_0(value: u32) -> __il::Gc<crate::Mono::Math::BigInteger> = "op_Implicit";
            static fn op_Inequality_BigInteger1(bi1: __il::Gc<crate::Mono::Math::BigInteger>, bi2: __il::Gc<crate::Mono::Math::BigInteger>) -> bool = "op_Inequality";
            static fn op_Inequality_u32_0(bi1: __il::Gc<crate::Mono::Math::BigInteger>, ui: u32) -> bool = "op_Inequality";
            static fn op_LeftShift(bi1: __il::Gc<crate::Mono::Math::BigInteger>, shiftVal: i32) -> __il::Gc<crate::Mono::Math::BigInteger>;
            static fn op_LessThan(bi1: __il::Gc<crate::Mono::Math::BigInteger>, bi2: __il::Gc<crate::Mono::Math::BigInteger>) -> bool;
            static fn op_LessThanOrEqual(bi1: __il::Gc<crate::Mono::Math::BigInteger>, bi2: __il::Gc<crate::Mono::Math::BigInteger>) -> bool;
            static fn op_Modulus_BigInteger1(bi1: __il::Gc<crate::Mono::Math::BigInteger>, bi2: __il::Gc<crate::Mono::Math::BigInteger>) -> __il::Gc<crate::Mono::Math::BigInteger> = "op_Modulus";
            static fn op_Modulus_u32_0(bi: __il::Gc<crate::Mono::Math::BigInteger>, ui: u32) -> u32 = "op_Modulus";
            static fn op_Multiply_BigInteger0(bi1: __il::Gc<crate::Mono::Math::BigInteger>, bi2: __il::Gc<crate::Mono::Math::BigInteger>) -> __il::Gc<crate::Mono::Math::BigInteger> = "op_Multiply";
            static fn op_Multiply_i32_1(bi: __il::Gc<crate::Mono::Math::BigInteger>, i: i32) -> __il::Gc<crate::Mono::Math::BigInteger> = "op_Multiply";
            static fn op_RightShift(bi1: __il::Gc<crate::Mono::Math::BigInteger>, shiftVal: i32) -> __il::Gc<crate::Mono::Math::BigInteger>;
            static fn op_Subtraction(bi1: __il::Gc<crate::Mono::Math::BigInteger>, bi2: __il::Gc<crate::Mono::Math::BigInteger>) -> __il::Gc<crate::Mono::Math::BigInteger>;
        }
    }
}
#[cfg(feature = "cordl_class_Mono+Math+BigInteger+Kernel")]
cordl_type! {
    #[il2cpp("Mono.Math", "BigInteger/Kernel", feature = "Mono+Math+BigInteger+Kernel")]
    class BigInteger_Kernel: __il::Il2CppObject {
        methods {
            static fn Compare(bi1: __il::Gc<crate::Mono::Math::BigInteger>, bi2: __il::Gc<crate::Mono::Math::BigInteger>) -> crate::Mono::Math::BigInteger_Sign;
            static fn DwordDivMod(n: __il::Gc<crate::Mono::Math::BigInteger>, d: u32) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Mono::Math::BigInteger>>>;
            static fn DwordMod(n: __il::Gc<crate::Mono::Math::BigInteger>, d: u32) -> u32;
            static fn LeftShift(bi: __il::Gc<crate::Mono::Math::BigInteger>, n: i32) -> __il::Gc<crate::Mono::Math::BigInteger>;
            static fn MinusEq(big: __il::Gc<crate::Mono::Math::BigInteger>, small: __il::Gc<crate::Mono::Math::BigInteger>);
            static fn Multiply(x: __il::Gc<__il::Il2CppArray<u32>>, xOffset: u32, xLen: u32, y: __il::Gc<__il::Il2CppArray<u32>>, yOffset: u32, yLen: u32, d: __il::Gc<__il::Il2CppArray<u32>>, dOffset: u32);
            static fn MultiplyByDword(n: __il::Gc<crate::Mono::Math::BigInteger>, f: u32) -> __il::Gc<crate::Mono::Math::BigInteger>;
            static fn MultiplyMod2p32pmod(x: __il::Gc<__il::Il2CppArray<u32>>, xOffset: i32, xLen: i32, y: __il::Gc<__il::Il2CppArray<u32>>, yOffest: i32, yLen: i32, d: __il::Gc<__il::Il2CppArray<u32>>, dOffset: i32, _cordl_mod: i32);
            static fn PlusEq(bi1: __il::Gc<crate::Mono::Math::BigInteger>, bi2: __il::Gc<crate::Mono::Math::BigInteger>);
            static fn RightShift(bi: __il::Gc<crate::Mono::Math::BigInteger>, n: i32) -> __il::Gc<crate::Mono::Math::BigInteger>;
            static fn SingleByteDivideInPlace(n: __il::Gc<crate::Mono::Math::BigInteger>, d: u32) -> u32;
            static fn Subtract(big: __il::Gc<crate::Mono::Math::BigInteger>, small: __il::Gc<crate::Mono::Math::BigInteger>) -> __il::Gc<crate::Mono::Math::BigInteger>;
            static fn modInverse_BigInteger1(bi: __il::Gc<crate::Mono::Math::BigInteger>, modulus: __il::Gc<crate::Mono::Math::BigInteger>) -> __il::Gc<crate::Mono::Math::BigInteger> = "modInverse";
            static fn modInverse_u32_0(bi: __il::Gc<crate::Mono::Math::BigInteger>, modulus: u32) -> u32 = "modInverse";
            static fn multiByteDivide(bi1: __il::Gc<crate::Mono::Math::BigInteger>, bi2: __il::Gc<crate::Mono::Math::BigInteger>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Mono::Math::BigInteger>>>;
        }
    }
}
#[cfg(feature = "cordl_class_Mono+Math+BigInteger+ModulusRing")]
cordl_type! {
    #[il2cpp("Mono.Math", "BigInteger/ModulusRing", feature = "Mono+Math+BigInteger+ModulusRing")]
    class BigInteger_ModulusRing: __il::Il2CppObject {
        fields {
            pub _cordl_mod: __il::Gc<crate::Mono::Math::BigInteger>,
            pub constant: __il::Gc<crate::Mono::Math::BigInteger>,
        }
        methods {
            inst fn BarrettReduction(x: __il::Gc<crate::Mono::Math::BigInteger>);
            inst fn Difference(a: __il::Gc<crate::Mono::Math::BigInteger>, b: __il::Gc<crate::Mono::Math::BigInteger>) -> __il::Gc<crate::Mono::Math::BigInteger>;
            inst fn Multiply(a: __il::Gc<crate::Mono::Math::BigInteger>, b: __il::Gc<crate::Mono::Math::BigInteger>) -> __il::Gc<crate::Mono::Math::BigInteger>;
            ctor fn New(modulus: __il::Gc<crate::Mono::Math::BigInteger>);
            inst fn Pow_BigInteger0(a: __il::Gc<crate::Mono::Math::BigInteger>, k: __il::Gc<crate::Mono::Math::BigInteger>) -> __il::Gc<crate::Mono::Math::BigInteger> = "Pow";
            inst fn Pow_u32_1(b: u32, exp: __il::Gc<crate::Mono::Math::BigInteger>) -> __il::Gc<crate::Mono::Math::BigInteger> = "Pow";
            inst fn _ctor(modulus: __il::Gc<crate::Mono::Math::BigInteger>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Mono+Math+BigInteger+Sign")]
cordl_type! {
    #[il2cpp("Mono.Math", "BigInteger/Sign")]
    enum BigInteger_Sign: i32 {
        Negative = -1i32,
        Positive = 1i32,
        Zero = 0i32,
    }
}
