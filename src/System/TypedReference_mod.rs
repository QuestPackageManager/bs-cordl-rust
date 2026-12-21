use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+TypedReference")]
cordl_type! {
    #[il2cpp("System", "TypedReference", feature = "System+TypedReference")]
    struct TypedReference {
        fields {
            pub _cordl_type: crate::System::RuntimeTypeHandle,
            pub Value: crate::System::IntPtr,
            pub Type: crate::System::IntPtr,
        }
        methods {
            virtual(0) fn Equals(o: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            static fn InternalMakeTypedReference(result: __il::Gc<__il::Il2CppObject>, target: __il::Gc<__il::Il2CppObject>, flds: __il::Gc<__il::Il2CppArray<crate::System::IntPtr>>, lastFieldType: __il::Gc<crate::System::RuntimeType>);
            static fn MakeTypedReference(target: __il::Gc<__il::Il2CppObject>, flds: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::FieldInfo>>>) -> crate::System::TypedReference;
            static fn SetTypedReference(target: crate::System::TypedReference, value: __il::Gc<__il::Il2CppObject>);
            inst fn get_IsNull() -> bool;
        }
    }
}
