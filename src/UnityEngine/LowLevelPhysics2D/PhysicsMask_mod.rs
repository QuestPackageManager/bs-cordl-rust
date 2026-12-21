use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsMask")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsMask", feature = "UnityEngine+LowLevelPhysics2D+PhysicsMask")]
    struct PhysicsMask {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<i32>,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub bitMask: u64,
        }
        types {
            #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsMask+SetBitIterator")]
            pub SetBitIterator = crate::UnityEngine::LowLevelPhysics2D::PhysicsMask_SetBitIterator;
        }
        methods {
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<i32>>;
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            static fn op_Implicit(bitMask: crate::UnityEngine::LowLevelPhysics2D::PhysicsMask) -> u64;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsMask+SetBitIterator")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsMask/SetBitIterator", feature = "UnityEngine+LowLevelPhysics2D+PhysicsMask+SetBitIterator")]
    struct PhysicsMask_SetBitIterator {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<i32>,
            crate::System::Collections::Generic::IEnumerator_1<i32>,
            crate::System::Collections::IEnumerable,
            crate::System::Collections::IEnumerator,
            crate::System::IDisposable,
        }
        fields {
            pub m_BitIndex: i32,
            pub bitMask: u64,
        }
        methods {
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<i32>>;
            inst fn System_Collections_Generic_IEnumerator_System_Int32__get_Current() -> i32 = "System.Collections.Generic.IEnumerator<System.Int32>.get_Current";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn System_Collections_IEnumerator_MoveNext() -> bool = "System.Collections.IEnumerator.MoveNext";
            inst fn System_Collections_IEnumerator_Reset() = "System.Collections.IEnumerator.Reset";
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn System_IDisposable_Dispose() = "System.IDisposable.Dispose";
            inst fn _ctor(bitMask: crate::UnityEngine::LowLevelPhysics2D::PhysicsMask) = ".ctor";
        }
    }
}
