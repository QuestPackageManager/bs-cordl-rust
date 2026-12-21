use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+LongArray")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC", "LongArray", feature = "Org+BouncyCastle+Math+EC+LongArray")]
    class LongArray: __il::Il2CppObject {
        fields {
            pub m_ints: __il::Gc<__il::Il2CppArray<i64>>,
        }
        consts {
            ZEROES: &'static str = "0000000000000000000000000000000000000000000000000000000000000000";
        }
        methods {
            static fn AddBoth(x: __il::Gc<__il::Il2CppArray<i64>>, xOff: i32, y1: __il::Gc<__il::Il2CppArray<i64>>, y1Off: i32, y2: __il::Gc<__il::Il2CppArray<i64>>, y2Off: i32, count: i32);
            inst fn AddOne() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::LongArray>;
            inst fn AddShiftedByBitsSafe(other: __il::Gc<crate::Org::BouncyCastle::Math::EC::LongArray>, otherDegree: i32, bits: i32);
            inst fn AddShiftedByWords(other: __il::Gc<crate::Org::BouncyCastle::Math::EC::LongArray>, words: i32);
            static fn AddShiftedDown(x: __il::Gc<__il::Il2CppArray<i64>>, xOff: i32, y: __il::Gc<__il::Il2CppArray<i64>>, yOff: i32, count: i32, shift: i32) -> i64;
            static fn AddShiftedUp(x: __il::Gc<__il::Il2CppArray<i64>>, xOff: i32, y: __il::Gc<__il::Il2CppArray<i64>>, yOff: i32, count: i32, shift: i32) -> i64;
            static fn Add_Il2CppArray_i32_i32_1(x: __il::Gc<__il::Il2CppArray<i64>>, xOff: i32, y: __il::Gc<__il::Il2CppArray<i64>>, yOff: i32, z: __il::Gc<__il::Il2CppArray<i64>>, zOff: i32, count: i32) = "Add";
            static fn Add_i32_0(x: __il::Gc<__il::Il2CppArray<i64>>, xOff: i32, y: __il::Gc<__il::Il2CppArray<i64>>, yOff: i32, count: i32) = "Add";
            static fn BitLength(w: i64) -> i32;
            inst fn Copy() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::LongArray>;
            inst fn CopyTo(z: __il::Gc<__il::Il2CppArray<i64>>, zOff: i32);
            inst fn Degree() -> i32;
            inst fn DegreeFrom(limit: i32) -> i32;
            static fn Distribute(x: __il::Gc<__il::Il2CppArray<i64>>, src: i32, dst1: i32, dst2: i32, count: i32);
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(4) fn Equals_LongArray1(other: __il::Gc<crate::Org::BouncyCastle::Math::EC::LongArray>) -> bool = "Equals";
            static fn FlipBit(buf: __il::Gc<__il::Il2CppArray<i64>>, off: i32, n: i32);
            static fn FlipVector(x: __il::Gc<__il::Il2CppArray<i64>>, xOff: i32, y: __il::Gc<__il::Il2CppArray<i64>>, yOff: i32, yLen: i32, bits: i32);
            static fn FlipWord(buf: __il::Gc<__il::Il2CppArray<i64>>, off: i32, bit: i32, word: i64);
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetUsedLength() -> i32;
            inst fn GetUsedLengthFrom(from: i32) -> i32;
            static fn Interleave(x: __il::Gc<__il::Il2CppArray<i64>>, xOff: i32, z: __il::Gc<__il::Il2CppArray<i64>>, zOff: i32, count: i32, width: i32);
            static fn Interleave2_32to64(x: i32) -> i64;
            static fn Interleave2_n_Il2CppArray_Il2CppArray_i32_i32_i32_0(x: __il::Gc<__il::Il2CppArray<i64>>, xOff: i32, z: __il::Gc<__il::Il2CppArray<i64>>, zOff: i32, count: i32, rounds: i32) = "Interleave2_n";
            static fn Interleave2_n_i64_1(x: i64, rounds: i32) -> i64 = "Interleave2_n";
            static fn Interleave3_13to65(x: i32) -> i64;
            static fn Interleave3_21to63(x: i32) -> i64;
            static fn Interleave3_Il2CppArray_i32_Il2CppArray_i32_i32_0(x: __il::Gc<__il::Il2CppArray<i64>>, xOff: i32, z: __il::Gc<__il::Il2CppArray<i64>>, zOff: i32, count: i32) = "Interleave3";
            static fn Interleave3_i64_1(x: i64) -> i64 = "Interleave3";
            static fn Interleave4_16to64(x: i32) -> i64;
            static fn Interleave5_Il2CppArray_i32_Il2CppArray_i32_i32_0(x: __il::Gc<__il::Il2CppArray<i64>>, xOff: i32, z: __il::Gc<__il::Il2CppArray<i64>>, zOff: i32, count: i32) = "Interleave5";
            static fn Interleave5_i64_1(x: i64) -> i64 = "Interleave5";
            static fn Interleave7_Il2CppArray_i32_Il2CppArray_i32_i32_0(x: __il::Gc<__il::Il2CppArray<i64>>, xOff: i32, z: __il::Gc<__il::Il2CppArray<i64>>, zOff: i32, count: i32) = "Interleave7";
            static fn Interleave7_i64_1(x: i64) -> i64 = "Interleave7";
            inst fn IsOne() -> bool;
            inst fn IsZero() -> bool;
            inst fn ModInverse(m: i32, ks: __il::Gc<__il::Il2CppArray<i32>>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::LongArray>;
            inst fn ModMultiply(other: __il::Gc<crate::Org::BouncyCastle::Math::EC::LongArray>, m: i32, ks: __il::Gc<__il::Il2CppArray<i32>>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::LongArray>;
            inst fn ModMultiplyAlt(other: __il::Gc<crate::Org::BouncyCastle::Math::EC::LongArray>, m: i32, ks: __il::Gc<__il::Il2CppArray<i32>>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::LongArray>;
            inst fn ModMultiplyLD(other: __il::Gc<crate::Org::BouncyCastle::Math::EC::LongArray>, m: i32, ks: __il::Gc<__il::Il2CppArray<i32>>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::LongArray>;
            inst fn ModReduce(m: i32, ks: __il::Gc<__il::Il2CppArray<i32>>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::LongArray>;
            inst fn ModSquare(m: i32, ks: __il::Gc<__il::Il2CppArray<i32>>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::LongArray>;
            inst fn ModSquareN(n: i32, m: i32, ks: __il::Gc<__il::Il2CppArray<i32>>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::LongArray>;
            inst fn Multiply(other: __il::Gc<crate::Org::BouncyCastle::Math::EC::LongArray>, m: i32, ks: __il::Gc<__il::Il2CppArray<i32>>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::LongArray>;
            static fn MultiplyWord(a: i64, b: __il::Gc<__il::Il2CppArray<i64>>, bLen: i32, c: __il::Gc<__il::Il2CppArray<i64>>, cOff: i32);
            ctor fn New_BigInteger3(bigInt: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            ctor fn New_Il2CppArray1(ints: __il::Gc<__il::Il2CppArray<i64>>);
            ctor fn New_Il2CppArray_i32_i32_2(ints: __il::Gc<__il::Il2CppArray<i64>>, off: i32, len: i32);
            ctor fn New_i32_0(intLen: i32);
            inst fn Reduce(m: i32, ks: __il::Gc<__il::Il2CppArray<i32>>);
            static fn ReduceBit(buf: __il::Gc<__il::Il2CppArray<i64>>, off: i32, bit: i32, m: i32, ks: __il::Gc<__il::Il2CppArray<i32>>);
            static fn ReduceBitWise(buf: __il::Gc<__il::Il2CppArray<i64>>, off: i32, BitLength: i32, m: i32, ks: __il::Gc<__il::Il2CppArray<i32>>);
            static fn ReduceInPlace(buf: __il::Gc<__il::Il2CppArray<i64>>, off: i32, len: i32, m: i32, ks: __il::Gc<__il::Il2CppArray<i32>>) -> i32;
            static fn ReduceResult(buf: __il::Gc<__il::Il2CppArray<i64>>, off: i32, len: i32, m: i32, ks: __il::Gc<__il::Il2CppArray<i32>>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::LongArray>;
            static fn ReduceVectorWise(buf: __il::Gc<__il::Il2CppArray<i64>>, off: i32, len: i32, words: i32, m: i32, ks: __il::Gc<__il::Il2CppArray<i32>>);
            static fn ReduceWord(buf: __il::Gc<__il::Il2CppArray<i64>>, off: i32, bit: i32, word: i64, m: i32, ks: __il::Gc<__il::Il2CppArray<i32>>);
            static fn ReduceWordWise(buf: __il::Gc<__il::Il2CppArray<i64>>, off: i32, len: i32, toBit: i32, m: i32, ks: __il::Gc<__il::Il2CppArray<i32>>);
            inst fn ResizedInts(newLen: i32) -> __il::Gc<__il::Il2CppArray<i64>>;
            static fn ShiftUp_Il2CppArray_i32_i32_1(x: __il::Gc<__il::Il2CppArray<i64>>, xOff: i32, z: __il::Gc<__il::Il2CppArray<i64>>, zOff: i32, count: i32, shift: i32) -> i64 = "ShiftUp";
            static fn ShiftUp_i32_0(x: __il::Gc<__il::Il2CppArray<i64>>, xOff: i32, count: i32, shift: i32) -> i64 = "ShiftUp";
            inst fn Square(m: i32, ks: __il::Gc<__il::Il2CppArray<i32>>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::LongArray>;
            static fn SquareInPlace(x: __il::Gc<__il::Il2CppArray<i64>>, xLen: i32, m: i32, ks: __il::Gc<__il::Il2CppArray<i32>>);
            static fn TestBit(buf: __il::Gc<__il::Il2CppArray<i64>>, off: i32, n: i32) -> bool;
            inst fn TestBitZero() -> bool;
            inst fn ToBigInteger() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_BigInteger3(bigInt: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = ".ctor";
            inst fn _ctor_Il2CppArray1(ints: __il::Gc<__il::Il2CppArray<i64>>) = ".ctor";
            inst fn _ctor_Il2CppArray_i32_i32_2(ints: __il::Gc<__il::Il2CppArray<i64>>, off: i32, len: i32) = ".ctor";
            inst fn _ctor_i32_0(intLen: i32) = ".ctor";
            inst fn get_Length() -> i32;
        }
    }
}
