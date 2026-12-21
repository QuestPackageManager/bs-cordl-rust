use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+RuntimeClassHandle")]
cordl_type! {
    #[il2cpp("Mono", "RuntimeClassHandle", feature = "Mono+RuntimeClassHandle")]
    struct RuntimeClassHandle {
        fields {
            pub value: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            static fn GetTypeFromClass(klass: __il::Gc<__il::Il2CppObject>) -> crate::System::IntPtr;
            inst fn GetTypeHandle() -> crate::System::RuntimeTypeHandle;
            inst fn _ctor_Il2CppObject0(value: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn _ctor_IntPtr1(ptr: crate::System::IntPtr) = ".ctor";
            inst fn get_Value() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
