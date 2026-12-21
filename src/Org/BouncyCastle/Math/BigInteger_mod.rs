use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+BigInteger")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math", "BigInteger", feature = "Org+BouncyCastle+Math+BigInteger")]
    class BigInteger: __il::Il2CppObject {
        fields {
            pub magnitude: __il::Gc<__il::Il2CppArray<i32>>,
            pub sign: i32,
            pub nBits: i32,
            pub nBitLength: i32,
            pub mQuote: i32,
        }
        consts {
            BitsPerByte: i32 = 8i32;
            BitsPerInt: i32 = 32i32;
            BytesPerInt: i32 = 4i32;
            IMASK: i64 = 4294967295i64;
            UIMASK: u64 = 4294967295u64;
            chunk10: i32 = 19i32;
            chunk16: i32 = 16i32;
            chunk2: i32 = 1i32;
            chunk8: i32 = 1i32;
        }
        methods {
            inst fn Abs() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn Add(value: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            static fn AddMagnitudes(a: __il::Gc<__il::Il2CppArray<i32>>, b: __il::Gc<__il::Il2CppArray<i32>>) -> __il::Gc<__il::Il2CppArray<i32>>;
            inst fn AddToMagnitude(magToAdd: __il::Gc<__il::Il2CppArray<i32>>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn And(value: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn AndNot(val: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            static fn AppendZeroExtendedString(sb: __il::Gc<crate::System::Text::StringBuilder>, s: __il::Gc<__il::Il2CppString>, minLength: i32);
            static fn Arbitrary(sizeInBits: i32) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            static fn BitCnt(i: i32) -> i32;
            static fn BitLen(w: i32) -> i32;
            static fn CalcBitLength(sign: i32, indx: i32, mag: __il::Gc<__il::Il2CppArray<i32>>) -> i32;
            inst fn CheckProbablePrime(certainty: i32, random: __il::Gc<crate::System::Random>, randomlySelected: bool) -> bool;
            inst fn ClearBit(n: i32) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            static fn CompareNoLeadingZeroes(xIndx: i32, x: __il::Gc<__il::Il2CppArray<i32>>, yIndx: i32, y: __il::Gc<__il::Il2CppArray<i32>>) -> i32;
            inst fn CompareTo_BigInteger2(value: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> i32 = "CompareTo";
            inst fn CompareTo_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> i32 = "CompareTo";
            static fn CompareTo_i32_Il2CppArray_i32_Il2CppArray1(xIndx: i32, x: __il::Gc<__il::Il2CppArray<i32>>, yIndx: i32, y: __il::Gc<__il::Il2CppArray<i32>>) -> i32 = "CompareTo";
            static fn CreateUValueOf(value: u64) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            static fn CreateValueOf(value: i64) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            static fn CreateWindowEntry(mult: i32, zeroes: i32) -> i32;
            inst fn DivideAndRemainder(val: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::BigInteger>>>;
            inst fn DivideWords(w: i32) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn Divide_BigInteger1(val: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger> = "Divide";
            inst fn Divide_Il2CppArray_Il2CppArray0(x: __il::Gc<__il::Il2CppArray<i32>>, y: __il::Gc<__il::Il2CppArray<i32>>) -> __il::Gc<__il::Il2CppArray<i32>> = "Divide";
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            static fn ExtEuclid(a: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, b: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, u1Out: __il::ByRefMut<__il::Gc<crate::Org::BouncyCastle::Math::BigInteger>>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn FlipBit(n: i32) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn FlipExistingBit(n: i32) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn Gcd(value: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            static fn GetByteLength(nBits: i32) -> i32;
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetLowestSetBit() -> i32;
            inst fn GetLowestSetBitMaskFirst(firstWordMask: i32) -> i32;
            inst fn GetMQuote() -> i32;
            static fn GetWindowList(mag: __il::Gc<__il::Il2CppArray<i32>>, extraBits: i32) -> __il::Gc<__il::Il2CppArray<i32>>;
            inst fn Inc() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn IsEqualMagnitude(x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> bool;
            inst fn IsProbablePrime__cordl_bool1(certainty: i32, randomlySelected: bool) -> bool = "IsProbablePrime";
            inst fn IsProbablePrime_i32_0(certainty: i32) -> bool = "IsProbablePrime";
            inst fn LastNBits(n: i32) -> __il::Gc<__il::Il2CppArray<i32>>;
            static fn MakeMagnitude(bytes: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, length: i32) -> __il::Gc<__il::Il2CppArray<i32>>;
            inst fn Max(value: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn Min(value: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn ModInverse(m: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            static fn ModInverse32(d: i32) -> i32;
            static fn ModInverse64(d: i64) -> i64;
            inst fn ModInversePow2(m: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn ModPow(e: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, m: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            static fn ModPowBarrett(b: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, e: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, m: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            static fn ModPowMonty(b: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, e: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, m: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, convert: bool) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            static fn MontgomeryReduce(x: __il::Gc<__il::Il2CppArray<i32>>, m: __il::Gc<__il::Il2CppArray<i32>>, mDash: u32);
            static fn MultiplyMonty(a: __il::Gc<__il::Il2CppArray<i32>>, x: __il::Gc<__il::Il2CppArray<i32>>, y: __il::Gc<__il::Il2CppArray<i32>>, m: __il::Gc<__il::Il2CppArray<i32>>, mDash: u32, smallMontyModulus: bool);
            static fn MultiplyMontyNIsOne(x: u32, y: u32, m: u32, mDash: u32) -> u32;
            inst fn Multiply_BigInteger1(val: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger> = "Multiply";
            static fn Multiply_Il2CppArray_Il2CppArray_Il2CppArray0(x: __il::Gc<__il::Il2CppArray<i32>>, y: __il::Gc<__il::Il2CppArray<i32>>, z: __il::Gc<__il::Il2CppArray<i32>>) -> __il::Gc<__il::Il2CppArray<i32>> = "Multiply";
            inst fn Negate() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            ctor fn New_Il2CppArray3(bytes: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_Il2CppArray_i32_i32_4(bytes: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, length: i32);
            ctor fn New_Il2CppString1(value: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_i32_2(str: __il::Gc<__il::Il2CppString>, radix: i32);
            ctor fn New_i32_Il2CppArray5(sign: i32, bytes: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_i32_Il2CppArray__cordl_bool0(signum: i32, mag: __il::Gc<__il::Il2CppArray<i32>>, checkMag: bool);
            ctor fn New_i32_Il2CppArray_i32_i32_6(sign: i32, bytes: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, length: i32);
            ctor fn New_i32_Random7(sizeInBits: i32, random: __il::Gc<crate::System::Random>);
            ctor fn New_i32_i32_Random8(bitLength: i32, certainty: i32, random: __il::Gc<crate::System::Random>);
            inst fn NextProbablePrime() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn Not() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn Or(value: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn Pow(exp: i32) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            static fn ProbablePrime(bitLength: i32, random: __il::Gc<crate::System::Random>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn QuickPow2Check() -> bool;
            inst fn RabinMillerTest__cordl_bool1(certainty: i32, random: __il::Gc<crate::System::Random>, randomlySelected: bool) -> bool = "RabinMillerTest";
            inst fn RabinMillerTest_i32_Random0(certainty: i32, random: __il::Gc<crate::System::Random>) -> bool = "RabinMillerTest";
            static fn ReduceBarrett(x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, m: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, mr: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, yu: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn RemainderWords(w: i32) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn Remainder_BigInteger2(n: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger> = "Remainder";
            static fn Remainder_Il2CppArray_Il2CppArray1(x: __il::Gc<__il::Il2CppArray<i32>>, y: __il::Gc<__il::Il2CppArray<i32>>) -> __il::Gc<__il::Il2CppArray<i32>> = "Remainder";
            inst fn Remainder_i32_0(m: i32) -> i32 = "Remainder";
            inst fn SetBit(n: i32) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            static fn ShiftLeftOneInPlace(x: __il::Gc<__il::Il2CppArray<i32>>, carry: i32) -> i32;
            static fn ShiftLeft_Il2CppArray_i32_0(mag: __il::Gc<__il::Il2CppArray<i32>>, n: i32) -> __il::Gc<__il::Il2CppArray<i32>> = "ShiftLeft";
            inst fn ShiftLeft_i32_1(n: i32) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger> = "ShiftLeft";
            inst fn ShiftRight(n: i32) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            static fn ShiftRightInPlace(start: i32, mag: __il::Gc<__il::Il2CppArray<i32>>, n: i32);
            static fn ShiftRightOneInPlace(start: i32, mag: __il::Gc<__il::Il2CppArray<i32>>);
            static fn SquareMonty(a: __il::Gc<__il::Il2CppArray<i32>>, x: __il::Gc<__il::Il2CppArray<i32>>, m: __il::Gc<__il::Il2CppArray<i32>>, mDash: u32, smallMontyModulus: bool);
            inst fn Square_1() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger> = "Square";
            static fn Square_Il2CppArray_Il2CppArray0(w: __il::Gc<__il::Il2CppArray<i32>>, x: __il::Gc<__il::Il2CppArray<i32>>) -> __il::Gc<__il::Il2CppArray<i32>> = "Square";
            inst fn Subtract_BigInteger1(n: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger> = "Subtract";
            static fn Subtract_i32_Il2CppArray_i32_Il2CppArray0(xStart: i32, x: __il::Gc<__il::Il2CppArray<i32>>, yStart: i32, y: __il::Gc<__il::Il2CppArray<i32>>) -> __il::Gc<__il::Il2CppArray<i32>> = "Subtract";
            inst fn TestBit(n: i32) -> bool;
            inst fn ToByteArrayUnsigned() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn ToByteArray_0() -> __il::Gc<__il::Il2CppArray<u8>> = "ToByteArray";
            inst fn ToByteArray__cordl_bool1(_cordl_unsigned: bool) -> __il::Gc<__il::Il2CppArray<u8>> = "ToByteArray";
            virtual(3) fn ToString_0() -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn ToString_StringBuilder_i32_IList_i32_BigInteger2(sb: __il::Gc<crate::System::Text::StringBuilder>, radix: i32, moduli: __il::Gc<crate::System::Collections::IList>, scale: i32, pos: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = "ToString";
            inst fn ToString_i32_1(radix: i32) -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn ValueOf(value: i64) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn Xor(value: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            static fn ZeroOut(x: __il::Gc<__il::Il2CppArray<i32>>);
            inst fn _cordl_Mod(m: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger> = "Mod";
            inst fn _ctor_Il2CppArray3(bytes: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_Il2CppArray_i32_i32_4(bytes: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, length: i32) = ".ctor";
            inst fn _ctor_Il2CppString1(value: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_i32_2(str: __il::Gc<__il::Il2CppString>, radix: i32) = ".ctor";
            inst fn _ctor_i32_Il2CppArray5(sign: i32, bytes: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_i32_Il2CppArray__cordl_bool0(signum: i32, mag: __il::Gc<__il::Il2CppArray<i32>>, checkMag: bool) = ".ctor";
            inst fn _ctor_i32_Il2CppArray_i32_i32_6(sign: i32, bytes: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, length: i32) = ".ctor";
            inst fn _ctor_i32_Random7(sizeInBits: i32, random: __il::Gc<crate::System::Random>) = ".ctor";
            inst fn _ctor_i32_i32_Random8(bitLength: i32, certainty: i32, random: __il::Gc<crate::System::Random>) = ".ctor";
            static fn doSubBigLil(bigMag: __il::Gc<__il::Il2CppArray<i32>>, lilMag: __il::Gc<__il::Il2CppArray<i32>>) -> __il::Gc<__il::Il2CppArray<i32>>;
            inst fn get_BitCount() -> i32;
            inst fn get_BitLength() -> i32;
            inst fn get_IntValue() -> i32;
            inst fn get_IntValueExact() -> i32;
            inst fn get_LongValue() -> i64;
            inst fn get_LongValueExact() -> i64;
            inst fn get_SignValue() -> i32;
        }
    }
}
