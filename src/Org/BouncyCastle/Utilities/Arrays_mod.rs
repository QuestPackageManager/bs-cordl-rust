use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Utilities+Arrays")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Utilities", "Arrays", feature = "Org+BouncyCastle+Utilities+Arrays")]
    class Arrays: __il::Il2CppObject, contract = Arrays_Methods {
        methods {
            static fn Append_i16_1(a: __il::Gc<__il::Il2CppArray<i16>>, b: i16) -> __il::Gc<__il::Il2CppArray<i16>> = "Append";
            static fn Append_i32_2(a: __il::Gc<__il::Il2CppArray<i32>>, b: i32) -> __il::Gc<__il::Il2CppArray<i32>> = "Append";
            static fn Append_u8_0(a: __il::Gc<__il::Il2CppArray<u8>>, b: u8) -> __il::Gc<__il::Il2CppArray<u8>> = "Append";
            static fn AreAllZeroes(buf: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32) -> bool;
            static fn AreEqual_Il2CppArray0(a: __il::Gc<__il::Il2CppArray<bool>>, b: __il::Gc<__il::Il2CppArray<bool>>) -> bool = "AreEqual";
            static fn AreEqual_Il2CppArray1(a: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, b: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>) -> bool = "AreEqual";
            static fn AreEqual_Il2CppArray2(a: __il::Gc<__il::Il2CppArray<u8>>, b: __il::Gc<__il::Il2CppArray<u8>>) -> bool = "AreEqual";
            static fn AreEqual_Il2CppArray4(a: __il::Gc<__il::Il2CppArray<i32>>, b: __il::Gc<__il::Il2CppArray<i32>>) -> bool = "AreEqual";
            static fn AreEqual_Il2CppArray5(a: __il::Gc<__il::Il2CppArray<u32>>, b: __il::Gc<__il::Il2CppArray<u32>>) -> bool = "AreEqual";
            static fn AreEqual_i32_i32_Il2CppArray_i32_i32_3(a: __il::Gc<__il::Il2CppArray<u8>>, aFromIndex: i32, aToIndex: i32, b: __il::Gc<__il::Il2CppArray<u8>>, bFromIndex: i32, bToIndex: i32) -> bool = "AreEqual";
            static fn AreSame(a: __il::Gc<__il::Il2CppArray<u8>>, b: __il::Gc<__il::Il2CppArray<u8>>) -> bool;
            static fn Clear_Il2CppArray0(data: __il::Gc<__il::Il2CppArray<u8>>) = "Clear";
            static fn Clear_Il2CppArray1(data: __il::Gc<__il::Il2CppArray<i32>>) = "Clear";
            static fn Clone_Il2CppArray0(data: __il::Gc<__il::Il2CppArray<bool>>) -> __il::Gc<__il::Il2CppArray<bool>> = "Clone";
            static fn Clone_Il2CppArray1(data: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>> = "Clone";
            static fn Clone_Il2CppArray2(data: __il::Gc<__il::Il2CppArray<i32>>) -> __il::Gc<__il::Il2CppArray<i32>> = "Clone";
            static fn Clone_Il2CppArray3(data: __il::Gc<__il::Il2CppArray<u32>>) -> __il::Gc<__il::Il2CppArray<u32>> = "Clone";
            static fn Clone_Il2CppArray4(data: __il::Gc<__il::Il2CppArray<i64>>) -> __il::Gc<__il::Il2CppArray<i64>> = "Clone";
            static fn Clone_Il2CppArray5(data: __il::Gc<__il::Il2CppArray<u64>>) -> __il::Gc<__il::Il2CppArray<u64>> = "Clone";
            static fn Clone_Il2CppArray6(data: __il::Gc<__il::Il2CppArray<u8>>, existing: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>> = "Clone";
            static fn Clone_Il2CppArray7(data: __il::Gc<__il::Il2CppArray<u64>>, existing: __il::Gc<__il::Il2CppArray<u64>>) -> __il::Gc<__il::Il2CppArray<u64>> = "Clone";
            static fn ConcatenateAll(vs: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppArray<u8>>>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn Concatenate_Il2CppArray_Il2CppArray0(a: __il::Gc<__il::Il2CppArray<u8>>, b: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>> = "Concatenate";
            static fn Concatenate_Il2CppArray_Il2CppArray1(a: __il::Gc<__il::Il2CppArray<i32>>, b: __il::Gc<__il::Il2CppArray<i32>>) -> __il::Gc<__il::Il2CppArray<i32>> = "Concatenate";
            static fn ConstantTimeAreEqual_Il2CppArray0(a: __il::Gc<__il::Il2CppArray<u8>>, b: __il::Gc<__il::Il2CppArray<u8>>) -> bool = "ConstantTimeAreEqual";
            static fn ConstantTimeAreEqual_i32_i32_Il2CppArray_i32_1(len: i32, a: __il::Gc<__il::Il2CppArray<u8>>, aOff: i32, b: __il::Gc<__il::Il2CppArray<u8>>, bOff: i32) -> bool = "ConstantTimeAreEqual";
            static fn Contains_i16_1(a: __il::Gc<__il::Il2CppArray<i16>>, n: i16) -> bool = "Contains";
            static fn Contains_i32_2(a: __il::Gc<__il::Il2CppArray<i32>>, n: i32) -> bool = "Contains";
            static fn Contains_u8_0(a: __il::Gc<__il::Il2CppArray<u8>>, n: u8) -> bool = "Contains";
            static fn CopyOfRange_Il2CppArray_i32_i32_0(data: __il::Gc<__il::Il2CppArray<u8>>, from: i32, to: i32) -> __il::Gc<__il::Il2CppArray<u8>> = "CopyOfRange";
            static fn CopyOfRange_Il2CppArray_i32_i32_1(data: __il::Gc<__il::Il2CppArray<i32>>, from: i32, to: i32) -> __il::Gc<__il::Il2CppArray<i32>> = "CopyOfRange";
            static fn CopyOfRange_Il2CppArray_i32_i32_2(data: __il::Gc<__il::Il2CppArray<i64>>, from: i32, to: i32) -> __il::Gc<__il::Il2CppArray<i64>> = "CopyOfRange";
            static fn CopyOfRange_Il2CppArray_i32_i32_3(data: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::BigInteger>>>, from: i32, to: i32) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::BigInteger>>> = "CopyOfRange";
            static fn CopyOf_Il2CppArray_i32_0(data: __il::Gc<__il::Il2CppArray<u8>>, newLength: i32) -> __il::Gc<__il::Il2CppArray<u8>> = "CopyOf";
            static fn CopyOf_Il2CppArray_i32_1(data: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, newLength: i32) -> __il::Gc<__il::Il2CppArray<__il::Il2CppChar>> = "CopyOf";
            static fn CopyOf_Il2CppArray_i32_2(data: __il::Gc<__il::Il2CppArray<i32>>, newLength: i32) -> __il::Gc<__il::Il2CppArray<i32>> = "CopyOf";
            static fn CopyOf_Il2CppArray_i32_3(data: __il::Gc<__il::Il2CppArray<i64>>, newLength: i32) -> __il::Gc<__il::Il2CppArray<i64>> = "CopyOf";
            static fn CopyOf_Il2CppArray_i32_4(data: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::BigInteger>>>, newLength: i32) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::BigInteger>>> = "CopyOf";
            static fn Fill_i32_i32_u8_1(buf: __il::Gc<__il::Il2CppArray<u8>>, from: i32, to: i32, b: u8) = "Fill";
            static fn Fill_u8_0(buf: __il::Gc<__il::Il2CppArray<u8>>, b: u8) = "Fill";
            static fn GetHashCode_Il2CppArray0(data: __il::Gc<__il::Il2CppArray<u8>>) -> i32 = "GetHashCode";
            static fn GetHashCode_Il2CppArray2(data: __il::Gc<__il::Il2CppArray<i32>>) -> i32 = "GetHashCode";
            static fn GetHashCode_Il2CppArray4(data: __il::Gc<__il::Il2CppArray<u32>>) -> i32 = "GetHashCode";
            static fn GetHashCode_Il2CppArray6(data: __il::Gc<__il::Il2CppArray<u64>>) -> i32 = "GetHashCode";
            static fn GetHashCode_i32_i32_1(data: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32) -> i32 = "GetHashCode";
            static fn GetHashCode_i32_i32_3(data: __il::Gc<__il::Il2CppArray<i32>>, off: i32, len: i32) -> i32 = "GetHashCode";
            static fn GetHashCode_i32_i32_5(data: __il::Gc<__il::Il2CppArray<u32>>, off: i32, len: i32) -> i32 = "GetHashCode";
            static fn GetHashCode_i32_i32_7(data: __il::Gc<__il::Il2CppArray<u64>>, off: i32, len: i32) -> i32 = "GetHashCode";
            static fn GetLength(from: i32, to: i32) -> i32;
            static fn HaveSameContents_Il2CppArray_Il2CppArray0(a: __il::Gc<__il::Il2CppArray<bool>>, b: __il::Gc<__il::Il2CppArray<bool>>) -> bool = "HaveSameContents";
            static fn HaveSameContents_Il2CppArray_Il2CppArray1(a: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, b: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>) -> bool = "HaveSameContents";
            static fn HaveSameContents_Il2CppArray_Il2CppArray2(a: __il::Gc<__il::Il2CppArray<u8>>, b: __il::Gc<__il::Il2CppArray<u8>>) -> bool = "HaveSameContents";
            static fn HaveSameContents_Il2CppArray_Il2CppArray3(a: __il::Gc<__il::Il2CppArray<i32>>, b: __il::Gc<__il::Il2CppArray<i32>>) -> bool = "HaveSameContents";
            static fn HaveSameContents_Il2CppArray_Il2CppArray4(a: __il::Gc<__il::Il2CppArray<u32>>, b: __il::Gc<__il::Il2CppArray<u32>>) -> bool = "HaveSameContents";
            static fn IsNullOrContainsNull(array: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> bool;
            static fn IsNullOrEmpty_Il2CppArray0(array: __il::Gc<__il::Il2CppArray<u8>>) -> bool = "IsNullOrEmpty";
            static fn IsNullOrEmpty_Il2CppArray1(array: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> bool = "IsNullOrEmpty";
            ctor fn New();
            static fn Prepend_i16_1(a: __il::Gc<__il::Il2CppArray<i16>>, b: i16) -> __il::Gc<__il::Il2CppArray<i16>> = "Prepend";
            static fn Prepend_i32_2(a: __il::Gc<__il::Il2CppArray<i32>>, b: i32) -> __il::Gc<__il::Il2CppArray<i32>> = "Prepend";
            static fn Prepend_u8_0(a: __il::Gc<__il::Il2CppArray<u8>>, b: u8) -> __il::Gc<__il::Il2CppArray<u8>> = "Prepend";
            static fn Reverse_Il2CppArray0(a: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>> = "Reverse";
            static fn Reverse_Il2CppArray1(a: __il::Gc<__il::Il2CppArray<i32>>) -> __il::Gc<__il::Il2CppArray<i32>> = "Reverse";
            static fn ToString(a: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
        }
    }
}
