use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+xxHash3")]
cordl_type! {
    #[il2cpp("Unity.Collections", "xxHash3", feature = "Unity+Collections+xxHash3")]
    class xxHash3: __il::Il2CppObject {
        consts {
            ACC_NB: i32 = 8i32;
            BLOCK_LEN: i32 = 1024i32;
            MIDSIZE_LASTOFFSET: i32 = 17i32;
            MIDSIZE_MAX: i32 = 240i32;
            MIDSIZE_STARTOFFSET: i32 = 3i32;
            NB_ROUNDS: i32 = 16i32;
            PRIME32_1: u32 = 2654435761u32;
            PRIME32_2: u32 = 2246822519u32;
            PRIME32_3: u32 = 3266489917u32;
            PRIME32_5: u32 = 374761393u32;
            PRIME64_1: u64 = 11400714785074694791u64;
            PRIME64_2: u64 = 14029467366897019727u64;
            PRIME64_3: u64 = 1609587929392839161u64;
            PRIME64_4: u64 = 9650029242287828579u64;
            PRIME64_5: u64 = 2870177450012600261u64;
            SECRET_CONSUME_RATE: i32 = 8i32;
            SECRET_KEY_MIN_SIZE: i32 = 136i32;
            SECRET_KEY_SIZE: i32 = 192i32;
            SECRET_LASTACC_START: i32 = 7i32;
            SECRET_MERGEACCS_START: i32 = 11i32;
            STRIPE_LEN: i32 = 64i32;
        }
        types {
            #[cfg(feature = "Unity+Collections+xxHash3+Hash128Long_00000A82_BurstDirectCall")]
            pub Hash128Long_00000A82_BurstDirectCall = crate::Unity::Collections::xxHash3_Hash128Long_00000A82_BurstDirectCall;
            #[cfg(feature = "Unity+Collections+xxHash3+Hash128Long_00000A82_PostfixBurstDelegate")]
            pub Hash128Long_00000A82_PostfixBurstDelegate = crate::Unity::Collections::xxHash3_Hash128Long_00000A82_PostfixBurstDelegate;
            #[cfg(feature = "Unity+Collections+xxHash3+Hash64Long_00000A7B_BurstDirectCall")]
            pub Hash64Long_00000A7B_BurstDirectCall = crate::Unity::Collections::xxHash3_Hash64Long_00000A7B_BurstDirectCall;
            #[cfg(feature = "Unity+Collections+xxHash3+Hash64Long_00000A7B_PostfixBurstDelegate")]
            pub Hash64Long_00000A7B_PostfixBurstDelegate = crate::Unity::Collections::xxHash3_Hash64Long_00000A7B_PostfixBurstDelegate;
            #[cfg(feature = "Unity+Collections+xxHash3+StreamingState")]
            pub StreamingState = crate::Unity::Collections::xxHash3_StreamingState;
            #[cfg(feature = "Unity+Collections+xxHash3+ulong2")]
            pub ulong2 = crate::Unity::Collections::xxHash3_ulong2;
        }
        methods {
            static fn Avalanche(h64: u64) -> u64;
            static fn AvalancheH64(h64: u64) -> u64;
            static fn Avx2Accumulate(acc: __il::Gc<__il::Il2CppObject>, input: __il::Gc<__il::Il2CppObject>, dest: __il::Gc<__il::Il2CppObject>, secret: __il::Gc<__il::Il2CppObject>, nbStripes: i64, isHash64: i32);
            static fn Avx2Accumulate512(acc: __il::Gc<__il::Il2CppObject>, input: __il::Gc<__il::Il2CppObject>, dest: __il::Gc<__il::Il2CppObject>, secret: __il::Gc<__il::Il2CppObject>);
            static fn Avx2HashLongInternalLoop(acc: __il::Gc<__il::Il2CppObject>, input: __il::Gc<__il::Il2CppObject>, dest: __il::Gc<__il::Il2CppObject>, length: i64, secret: __il::Gc<__il::Il2CppObject>, isHash64: i32);
            static fn Avx2ScrambleAcc(acc: __il::Gc<__il::Il2CppObject>, secret: __il::Gc<__il::Il2CppObject>);
            static fn DefaultAccumulate(acc: __il::Gc<__il::Il2CppObject>, input: __il::Gc<__il::Il2CppObject>, dest: __il::Gc<__il::Il2CppObject>, secret: __il::Gc<__il::Il2CppObject>, nbStripes: i64, isHash64: i32);
            static fn DefaultAccumulate512(acc: __il::Gc<__il::Il2CppObject>, input: __il::Gc<__il::Il2CppObject>, dest: __il::Gc<__il::Il2CppObject>, secret: __il::Gc<__il::Il2CppObject>, isHash64: i32);
            static fn DefaultHashLongInternalLoop(acc: __il::Gc<__il::Il2CppObject>, input: __il::Gc<__il::Il2CppObject>, dest: __il::Gc<__il::Il2CppObject>, length: i64, secret: __il::Gc<__il::Il2CppObject>, isHash64: i32);
            static fn DefaultScrambleAcc(acc: __il::Gc<__il::Il2CppObject>, secret: __il::Gc<__il::Il2CppObject>);
            static fn EncodeSecretKey(dst: __il::Gc<__il::Il2CppObject>, secret: __il::Gc<__il::Il2CppObject>, seed: u64);
            static fn Hash128Internal(input: __il::Gc<__il::Il2CppObject>, dest: __il::Gc<__il::Il2CppObject>, length: i64, secret: __il::Gc<__il::Il2CppObject>, seed: u64, result: __il::ByRefMut<crate::Unity::Mathematics::uint4>);
            static fn Hash128Len0To16(input: __il::Gc<__il::Il2CppObject>, length: i64, secret: __il::Gc<__il::Il2CppObject>, seed: u64, result: __il::ByRefMut<crate::Unity::Mathematics::uint4>);
            static fn Hash128Len129To240(input: __il::Gc<__il::Il2CppObject>, length: i64, secret: __il::Gc<__il::Il2CppObject>, seed: u64, result: __il::ByRefMut<crate::Unity::Mathematics::uint4>);
            static fn Hash128Len17To128(input: __il::Gc<__il::Il2CppObject>, length: i64, secret: __il::Gc<__il::Il2CppObject>, seed: u64, result: __il::ByRefMut<crate::Unity::Mathematics::uint4>);
            static fn Hash128Len1To3(input: __il::Gc<__il::Il2CppObject>, length: i64, secret: __il::Gc<__il::Il2CppObject>, seed: u64, result: __il::ByRefMut<crate::Unity::Mathematics::uint4>);
            static fn Hash128Len4To8(input: __il::Gc<__il::Il2CppObject>, len: i64, secret: __il::Gc<__il::Il2CppObject>, seed: u64, result: __il::ByRefMut<crate::Unity::Mathematics::uint4>);
            static fn Hash128Len9To16(input: __il::Gc<__il::Il2CppObject>, len: i64, secret: __il::Gc<__il::Il2CppObject>, seed: u64, result: __il::ByRefMut<crate::Unity::Mathematics::uint4>);
            static fn Hash128Long(input: __il::Gc<__il::Il2CppObject>, dest: __il::Gc<__il::Il2CppObject>, length: i64, secret: __il::Gc<__il::Il2CppObject>, result: __il::ByRefMut<crate::Unity::Mathematics::uint4>);
            static fn Hash128Long_BurstManaged(input: __il::Gc<__il::Il2CppObject>, dest: __il::Gc<__il::Il2CppObject>, length: i64, secret: __il::Gc<__il::Il2CppObject>, result: __il::ByRefMut<crate::Unity::Mathematics::uint4>) = "Hash128Long$BurstManaged";
            static fn Hash128_ByRef1<T>(input: __il::ByRef<T>) -> crate::Unity::Mathematics::uint4 = "Hash128";
            static fn Hash128_Il2CppObject_Il2CppObject_i64_2(input: __il::Gc<__il::Il2CppObject>, destination: __il::Gc<__il::Il2CppObject>, length: i64) -> crate::Unity::Mathematics::uint4 = "Hash128";
            static fn Hash128_Il2CppObject_Il2CppObject_i64_u64_4(input: __il::Gc<__il::Il2CppObject>, destination: __il::Gc<__il::Il2CppObject>, length: i64, seed: u64) -> crate::Unity::Mathematics::uint4 = "Hash128";
            static fn Hash128_Il2CppObject_i64_0(input: __il::Gc<__il::Il2CppObject>, length: i64) -> crate::Unity::Mathematics::uint4 = "Hash128";
            static fn Hash128_Il2CppObject_i64_u64_3(input: __il::Gc<__il::Il2CppObject>, length: i64, seed: u64) -> crate::Unity::Mathematics::uint4 = "Hash128";
            static fn Hash64Internal(input: __il::Gc<__il::Il2CppObject>, dest: __il::Gc<__il::Il2CppObject>, length: i64, secret: __il::Gc<__il::Il2CppObject>, seed: u64) -> u64;
            static fn Hash64Len0To16(input: __il::Gc<__il::Il2CppObject>, length: i64, secret: __il::Gc<__il::Il2CppObject>, seed: u64) -> u64;
            static fn Hash64Len129To240(input: __il::Gc<__il::Il2CppObject>, length: i64, secret: __il::Gc<__il::Il2CppObject>, seed: u64) -> u64;
            static fn Hash64Len17To128(input: __il::Gc<__il::Il2CppObject>, length: i64, secret: __il::Gc<__il::Il2CppObject>, seed: u64) -> u64;
            static fn Hash64Len1To3(input: __il::Gc<__il::Il2CppObject>, len: i64, secret: __il::Gc<__il::Il2CppObject>, seed: u64) -> u64;
            static fn Hash64Len4To8(input: __il::Gc<__il::Il2CppObject>, length: i64, secret: __il::Gc<__il::Il2CppObject>, seed: u64) -> u64;
            static fn Hash64Len9To16(input: __il::Gc<__il::Il2CppObject>, length: i64, secret: __il::Gc<__il::Il2CppObject>, seed: u64) -> u64;
            static fn Hash64Long(input: __il::Gc<__il::Il2CppObject>, dest: __il::Gc<__il::Il2CppObject>, length: i64, secret: __il::Gc<__il::Il2CppObject>) -> u64;
            static fn Hash64Long_BurstManaged(input: __il::Gc<__il::Il2CppObject>, dest: __il::Gc<__il::Il2CppObject>, length: i64, secret: __il::Gc<__il::Il2CppObject>) -> u64 = "Hash64Long$BurstManaged";
            static fn Hash64_ByRef1<T>(input: __il::ByRef<T>) -> crate::Unity::Mathematics::uint2 = "Hash64";
            static fn Hash64_Il2CppObject_i64_0(input: __il::Gc<__il::Il2CppObject>, length: i64) -> crate::Unity::Mathematics::uint2 = "Hash64";
            static fn Hash64_Il2CppObject_i64_u64_2(input: __il::Gc<__il::Il2CppObject>, length: i64, seed: u64) -> crate::Unity::Mathematics::uint2 = "Hash64";
            static fn MergeAcc(acc: __il::Gc<__il::Il2CppObject>, secret: __il::Gc<__il::Il2CppObject>, start: u64) -> u64;
            static fn Mix16(input: __il::Gc<__il::Il2CppObject>, secret: __il::Gc<__il::Il2CppObject>, seed: u64) -> u64;
            static fn Mix2Acc(acc0: u64, acc1: u64, secret: __il::Gc<__il::Il2CppObject>) -> u64;
            static fn Mix32(acc: crate::Unity::Collections::xxHash3_ulong2, input_1: __il::Gc<__il::Il2CppObject>, input_2: __il::Gc<__il::Il2CppObject>, secret: __il::Gc<__il::Il2CppObject>, seed: u64) -> crate::Unity::Collections::xxHash3_ulong2;
            static fn Mul128Fold64(lhs: u64, rhs: u64) -> u64;
            static fn Mul32To64(x: u32, y: u32) -> u64;
            static fn Read32LE_Il2CppObject0(addr: __il::Gc<__il::Il2CppObject>) -> u32 = "Read32LE";
            static fn Read32LE_u32_1(addr: __il::Gc<__il::Il2CppObject>, value: u32) = "Read32LE";
            static fn Read64LE(addr: __il::Gc<__il::Il2CppObject>) -> u64;
            static fn RotL32(x: u32, r: i32) -> u32;
            static fn RotL64(x: u64, r: i32) -> u64;
            static fn Swap32(x: u32) -> u32;
            static fn Swap64(x: u64) -> u64;
            static fn ToUint2(u: u64) -> crate::Unity::Mathematics::uint2;
            static fn ToUint4(ul0: u64, ul1: u64) -> crate::Unity::Mathematics::uint4;
            static fn Write64LE(addr: __il::Gc<__il::Il2CppObject>, value: u64);
            static fn XorShift64(v64: u64, shift: i32) -> u64;
            static fn rrmxmx(h64: u64, length: u64) -> u64;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+xxHash3+Hash128Long_00000A82_BurstDirectCall")]
cordl_type! {
    #[il2cpp("Unity.Collections", "xxHash3/Hash128Long_00000A82$BurstDirectCall", feature = "Unity+Collections+xxHash3+Hash128Long_00000A82_BurstDirectCall")]
    class xxHash3_Hash128Long_00000A82_BurstDirectCall: __il::Il2CppObject {
        methods {
            static fn GetFunctionPointer() -> crate::System::IntPtr;
            static fn GetFunctionPointerDiscard(arg0: __il::ByRefMut<crate::System::IntPtr>);
            static fn Invoke(input: __il::Gc<__il::Il2CppObject>, dest: __il::Gc<__il::Il2CppObject>, length: i64, secret: __il::Gc<__il::Il2CppObject>, result: __il::ByRefMut<crate::Unity::Mathematics::uint4>);
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+xxHash3+Hash128Long_00000A82_PostfixBurstDelegate")]
cordl_type! {
    #[il2cpp("Unity.Collections", "xxHash3/Hash128Long_00000A82$PostfixBurstDelegate", feature = "Unity+Collections+xxHash3+Hash128Long_00000A82_PostfixBurstDelegate")]
    class xxHash3_Hash128Long_00000A82_PostfixBurstDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(input: __il::Gc<__il::Il2CppObject>, dest: __il::Gc<__il::Il2CppObject>, length: i64, secret: __il::Gc<__il::Il2CppObject>, result: __il::ByRefMut<crate::Unity::Mathematics::uint4>, arg5: __il::Gc<crate::System::AsyncCallback>, arg6: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(arg0: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(input: __il::Gc<__il::Il2CppObject>, dest: __il::Gc<__il::Il2CppObject>, length: i64, secret: __il::Gc<__il::Il2CppObject>, result: __il::ByRefMut<crate::Unity::Mathematics::uint4>);
            ctor fn New(arg0: __il::Gc<__il::Il2CppObject>, arg1: crate::System::IntPtr);
            inst fn _ctor(arg0: __il::Gc<__il::Il2CppObject>, arg1: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+xxHash3+Hash64Long_00000A7B_BurstDirectCall")]
cordl_type! {
    #[il2cpp("Unity.Collections", "xxHash3/Hash64Long_00000A7B$BurstDirectCall", feature = "Unity+Collections+xxHash3+Hash64Long_00000A7B_BurstDirectCall")]
    class xxHash3_Hash64Long_00000A7B_BurstDirectCall: __il::Il2CppObject {
        methods {
            static fn GetFunctionPointer() -> crate::System::IntPtr;
            static fn GetFunctionPointerDiscard(arg0: __il::ByRefMut<crate::System::IntPtr>);
            static fn Invoke(input: __il::Gc<__il::Il2CppObject>, dest: __il::Gc<__il::Il2CppObject>, length: i64, secret: __il::Gc<__il::Il2CppObject>) -> u64;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+xxHash3+Hash64Long_00000A7B_PostfixBurstDelegate")]
cordl_type! {
    #[il2cpp("Unity.Collections", "xxHash3/Hash64Long_00000A7B$PostfixBurstDelegate", feature = "Unity+Collections+xxHash3+Hash64Long_00000A7B_PostfixBurstDelegate")]
    class xxHash3_Hash64Long_00000A7B_PostfixBurstDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(input: __il::Gc<__il::Il2CppObject>, dest: __il::Gc<__il::Il2CppObject>, length: i64, secret: __il::Gc<__il::Il2CppObject>, arg4: __il::Gc<crate::System::AsyncCallback>, arg5: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(arg0: __il::Gc<crate::System::IAsyncResult>) -> u64;
            virtual(13) fn Invoke(input: __il::Gc<__il::Il2CppObject>, dest: __il::Gc<__il::Il2CppObject>, length: i64, secret: __il::Gc<__il::Il2CppObject>) -> u64;
            ctor fn New(arg0: __il::Gc<__il::Il2CppObject>, arg1: crate::System::IntPtr);
            inst fn _ctor(arg0: __il::Gc<__il::Il2CppObject>, arg1: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+xxHash3+StreamingState")]
cordl_type! {
    #[il2cpp("Unity.Collections", "xxHash3/StreamingState", feature = "Unity+Collections+xxHash3+StreamingState")]
    struct xxHash3_StreamingState {
        fields {
            pub State: crate::Unity::Collections::xxHash3_StreamingState_StreamingStateData,
        }
        types {
            #[cfg(feature = "Unity+Collections+xxHash3+StreamingState+StreamingStateData")]
            pub StreamingStateData = crate::Unity::Collections::xxHash3_StreamingState_StreamingStateData;
        }
        methods {
            inst fn CheckKeySize(isHash64: i32);
            inst fn ConsumeStripes(acc: __il::Gc<__il::Il2CppObject>, nbStripesSoFar: __il::ByRefMut<i32>, input: __il::Gc<__il::Il2CppObject>, totalStripes: i64, secret: __il::Gc<__il::Il2CppObject>, isHash64: i32);
            inst fn DigestHash128() -> crate::Unity::Mathematics::uint4;
            inst fn DigestHash64() -> crate::Unity::Mathematics::uint2;
            inst fn DigestLong(acc: __il::Gc<__il::Il2CppObject>, secret: __il::Gc<__il::Il2CppObject>, isHash64: i32);
            inst fn Reset(isHash64: bool, seed: u64);
            inst fn Update_ByRef1<T>(input: __il::ByRef<T>) = "Update";
            inst fn Update_Il2CppObject_i32_0(input: __il::Gc<__il::Il2CppObject>, length: i32) = "Update";
            inst fn _ctor(isHash64: bool, seed: u64) = ".ctor";
            inst fn get_Acc() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_Buffer() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_SecretKey() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+xxHash3+StreamingState+StreamingStateData")]
cordl_type! {
    #[il2cpp("Unity.Collections", "xxHash3/StreamingState/StreamingStateData", feature = "Unity+Collections+xxHash3+StreamingState+StreamingStateData")]
    struct xxHash3_StreamingState_StreamingStateData, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<544, u64>,
        }
        accessors {
            safe fn Acc, set_Acc: u64 = 0x0;
            safe fn Buffer, set_Buffer: u8 = 0x40;
            safe fn IsHash64, set_IsHash64: i32 = 0x140;
            safe fn BufferedSize, set_BufferedSize: i32 = 0x144;
            safe fn NbStripesSoFar, set_NbStripesSoFar: i32 = 0x148;
            safe fn TotalLength, set_TotalLength: i64 = 0x150;
            safe fn Seed, set_Seed: u64 = 0x158;
            safe fn SecretKey, set_SecretKey: u8 = 0x160;
            safe fn _PadEnd, set__PadEnd: u8 = 0x21c;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+xxHash3+ulong2")]
cordl_type! {
    #[il2cpp("Unity.Collections", "xxHash3/ulong2", feature = "Unity+Collections+xxHash3+ulong2")]
    struct xxHash3_ulong2 {
        fields {
            pub x: u64,
            pub y: u64,
        }
        methods {
            inst fn _ctor(x: u64, y: u64) = ".ctor";
        }
    }
}
