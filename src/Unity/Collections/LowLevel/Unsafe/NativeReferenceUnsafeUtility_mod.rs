use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+NativeReferenceUnsafeUtility")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "NativeReferenceUnsafeUtility", feature = "Unity+Collections+LowLevel+Unsafe+NativeReferenceUnsafeUtility")]
    class NativeReferenceUnsafeUtility: __il::Il2CppObject {
        methods {
            static fn GetUnsafePtr<T>(reference: crate::Unity::Collections::NativeReference_1<T>) -> __il::Gc<__il::Il2CppObject>;
            static fn GetUnsafePtrWithoutChecks<T>(reference: crate::Unity::Collections::NativeReference_1<T>) -> __il::Gc<__il::Il2CppObject>;
            static fn GetUnsafeReadOnlyPtr<T>(reference: crate::Unity::Collections::NativeReference_1<T>) -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
