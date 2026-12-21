use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+SafeStringMarshal")]
cordl_type! {
    #[il2cpp("Mono", "SafeStringMarshal", feature = "Mono+SafeStringMarshal")]
    struct SafeStringMarshal {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub str: __il::Gc<__il::Il2CppString>,
            pub marshaled_string: crate::System::IntPtr,
        }
        methods {
            inst fn Dispose();
            static fn GFree(ptr: crate::System::IntPtr);
            static fn StringToUtf8(str: __il::Gc<__il::Il2CppString>) -> crate::System::IntPtr;
            static fn StringToUtf8_icall(str: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> crate::System::IntPtr;
            inst fn _ctor(str: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_Value() -> crate::System::IntPtr;
        }
    }
}
