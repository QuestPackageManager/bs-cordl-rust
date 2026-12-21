use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Hash128")]
cordl_type! {
    #[il2cpp("UnityEngine", "Hash128", feature = "UnityEngine+Hash128")]
    struct Hash128 {
        implements {
            crate::System::IComparable,
            crate::System::IComparable_1<crate::UnityEngine::Hash128>,
            crate::System::IEquatable_1<crate::UnityEngine::Hash128>,
        }
        fields {
            pub u64_0: u64,
            pub u64_1: u64,
        }
        consts {
            kConst: u64 = 16045690984833335023u64;
        }
        methods {
            inst fn Append_ByRefMut0<T>(val: __il::ByRefMut<T>) = "Append";
            inst fn Append_i32_1(val: i32) = "Append";
            inst fn CompareTo_Hash128_0(rhs: crate::UnityEngine::Hash128) -> i32 = "CompareTo";
            inst fn CompareTo_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> i32 = "CompareTo";
            static fn ComputeFromPtr(data: crate::System::IntPtr, start: i32, count: i32, elemSize: i32, hash: __il::ByRefMut<crate::UnityEngine::Hash128>);
            static fn ComputeFromString(data: __il::Gc<__il::Il2CppString>, hash: __il::ByRefMut<crate::UnityEngine::Hash128>);
            static fn ComputeFromString_Injected(data: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, hash: __il::ByRefMut<crate::UnityEngine::Hash128>);
            static fn Compute_ByRefMut1<T>(val: __il::ByRefMut<T>) -> crate::UnityEngine::Hash128 = "Compute";
            static fn Compute_Il2CppString0(data: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::Hash128 = "Compute";
            static fn Compute_i32_2(val: i32) -> crate::UnityEngine::Hash128 = "Compute";
            inst fn Equals_Hash128_1(obj: crate::UnityEngine::Hash128) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            static fn Hash128ToStringImpl(hash: crate::UnityEngine::Hash128) -> __il::Gc<__il::Il2CppString>;
            static fn Hash128ToStringImpl_Injected(hash: __il::ByRef<crate::UnityEngine::Hash128>, ret: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            static fn Parse(hashString: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::Hash128;
            static fn Parse_Injected(hashString: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, ret: __il::ByRefMut<crate::UnityEngine::Hash128>);
            static fn Rot64(x: __il::ByRefMut<u64>, k: i32);
            static fn ShortEnd(h0: __il::ByRefMut<u64>, h1: __il::ByRefMut<u64>, h2: __il::ByRefMut<u64>, h3: __il::ByRefMut<u64>);
            inst fn ShortHash4(data: u32);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(u64_0: u64, u64_1: u64) = ".ctor";
            inst fn get_isValid() -> bool;
            static fn op_Equality(hash1: crate::UnityEngine::Hash128, hash2: crate::UnityEngine::Hash128) -> bool;
            static fn op_GreaterThan(x: crate::UnityEngine::Hash128, y: crate::UnityEngine::Hash128) -> bool;
            static fn op_Inequality(hash1: crate::UnityEngine::Hash128, hash2: crate::UnityEngine::Hash128) -> bool;
            static fn op_LessThan(x: crate::UnityEngine::Hash128, y: crate::UnityEngine::Hash128) -> bool;
        }
    }
}
