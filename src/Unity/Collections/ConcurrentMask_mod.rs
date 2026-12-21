use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+ConcurrentMask")]
cordl_type! {
    #[il2cpp("Unity.Collections", "ConcurrentMask", feature = "Unity+Collections+ConcurrentMask")]
    class ConcurrentMask: __il::Il2CppObject {
        consts {
            EmptyAfterFree: i32 = 0i32;
            EmptyBeforeAllocation: i32 = 0i32;
            ErrorAllocationCrossesWordBoundary: i32 = -3i32;
            ErrorFailedToAllocate: i32 = -2i32;
            ErrorFailedToFree: i32 = -1i32;
        }
        methods {
            static fn AtomicAnd(destination: __il::ByRefMut<i64>, source: i64) -> i64;
            static fn AtomicOr(destination: __il::ByRefMut<i64>, source: i64) -> i64;
            static fn MakeMask(offset: i32, bits: i32) -> i64;
            ctor fn New();
            static fn Succeeded(error: i32) -> bool;
            static fn TryAllocate_ByRefMut1(l: __il::ByRefMut<i64>, offset: __il::ByRefMut<i32>, bits: i32) -> i32 = "TryAllocate";
            static fn TryAllocate_ByRefMut5<T>(t: __il::ByRefMut<T>, offset: __il::ByRefMut<i32>, bits: i32) -> i32 = "TryAllocate";
            static fn TryAllocate_ByRefMut_i32_4<T>(t: __il::ByRefMut<T>, offset: __il::ByRefMut<i32>, begin: i32, bits: i32) -> i32 = "TryAllocate";
            static fn TryAllocate_ByRefMut_i32_i32_3<T>(t: __il::ByRefMut<T>, offset: __il::ByRefMut<i32>, begin: i32, end: i32, bits: i32) -> i32 = "TryAllocate";
            static fn TryAllocate_i32_0(l: __il::ByRefMut<i64>, offset: i32, bits: i32) -> i32 = "TryAllocate";
            static fn TryAllocate_i32_2<T>(t: __il::ByRefMut<T>, offset: i32, bits: i32) -> i32 = "TryAllocate";
            static fn TryFree_ByRefMut_i32_i32_0(l: __il::ByRefMut<i64>, offset: i32, bits: i32) -> i32 = "TryFree";
            static fn TryFree_ByRefMut_i32_i32_1<T>(t: __il::ByRefMut<T>, offset: i32, bits: i32) -> i32 = "TryFree";
            inst fn _ctor() = ".ctor";
            static fn foundAtLeastThisManyConsecutiveOnes(value: i64, minimum: i32, offset: __il::ByRefMut<i32>, count: __il::ByRefMut<i32>) -> bool;
            static fn foundAtLeastThisManyConsecutiveZeroes(value: i64, minimum: i32, offset: __il::ByRefMut<i32>, count: __il::ByRefMut<i32>) -> bool;
            static fn longestConsecutiveOnes(value: i64, offset: __il::ByRefMut<i32>, count: __il::ByRefMut<i32>);
        }
    }
}
