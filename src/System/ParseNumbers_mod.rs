use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ParseNumbers")]
cordl_type! {
    #[il2cpp("System", "ParseNumbers", feature = "System+ParseNumbers")]
    class ParseNumbers: __il::Il2CppObject {
        methods {
            static fn EatWhiteSpace(s: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, i: __il::ByRefMut<i32>);
            static fn GrabInts(radix: i32, s: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, i: __il::ByRefMut<i32>, isUnsigned: bool) -> i32;
            static fn GrabLongs(radix: i32, s: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, i: __il::ByRefMut<i32>, isUnsigned: bool) -> i64;
            static fn IntToString(n: i32, radix: i32, width: i32, paddingChar: __il::Il2CppChar, flags: i32) -> __il::Gc<__il::Il2CppString>;
            static fn IsDigit(c: __il::Il2CppChar, radix: i32, result: __il::ByRefMut<i32>) -> bool;
            static fn LongToString(n: i64, radix: i32, width: i32, paddingChar: __il::Il2CppChar, flags: i32) -> __il::Gc<__il::Il2CppString>;
            static fn StringToInt_ByRefMut1(s: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, radix: i32, flags: i32, currPos: __il::ByRefMut<i32>) -> i32 = "StringToInt";
            static fn StringToInt_ReadOnlySpan_1_i32_i32_0(s: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, radix: i32, flags: i32) -> i32 = "StringToInt";
            static fn StringToLong_ByRefMut1(s: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, radix: i32, flags: i32, currPos: __il::ByRefMut<i32>) -> i64 = "StringToLong";
            static fn StringToLong_ReadOnlySpan_1_i32_i32_0(s: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, radix: i32, flags: i32) -> i64 = "StringToLong";
            static fn ThrowOverflowInt32Exception();
            static fn ThrowOverflowInt64Exception();
            static fn ThrowOverflowUInt32Exception();
            static fn ThrowOverflowUInt64Exception();
        }
    }
}
