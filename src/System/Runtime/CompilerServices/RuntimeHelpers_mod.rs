use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+RuntimeHelpers")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "RuntimeHelpers", feature = "System+Runtime+CompilerServices+RuntimeHelpers")]
    class RuntimeHelpers: __il::Il2CppObject {
        methods {
            static fn EnsureSufficientExecutionStack();
            static fn GetHashCode(o: __il::Gc<__il::Il2CppObject>) -> i32;
            static fn GetObjectValue(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            static fn InitializeArray_IntPtr0(array: __il::Gc<crate::System::Array>, fldHandle: crate::System::IntPtr) = "InitializeArray";
            static fn InitializeArray_RuntimeFieldHandle1(array: __il::Gc<crate::System::Array>, fldHandle: crate::System::RuntimeFieldHandle) = "InitializeArray";
            static fn IsReferenceOrContainsReferences<T>() -> bool;
            static fn PrepareConstrainedRegions();
            static fn RunClassConstructor_IntPtr0(_cordl_type: crate::System::IntPtr) = "RunClassConstructor";
            static fn RunClassConstructor_RuntimeTypeHandle1(_cordl_type: crate::System::RuntimeTypeHandle) = "RunClassConstructor";
            static fn SufficientExecutionStack() -> bool;
            static fn TryEnsureSufficientExecutionStack() -> bool;
            static fn get_OffsetToStringData() -> i32;
        }
    }
}
