use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TrackedReference")]
cordl_type! {
    #[il2cpp("UnityEngine", "TrackedReference", feature = "UnityEngine+TrackedReference")]
    class TrackedReference: __il::Il2CppObject {
        fields {
            pub m_Ptr: crate::System::IntPtr,
        }
        methods {
            virtual(0) fn Equals(o: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            static fn op_Equality(x: __il::Gc<crate::UnityEngine::TrackedReference>, y: __il::Gc<crate::UnityEngine::TrackedReference>) -> bool;
            static fn op_Implicit(exists: __il::Gc<crate::UnityEngine::TrackedReference>) -> bool;
            static fn op_Inequality(x: __il::Gc<crate::UnityEngine::TrackedReference>, y: __il::Gc<crate::UnityEngine::TrackedReference>) -> bool;
        }
    }
}
