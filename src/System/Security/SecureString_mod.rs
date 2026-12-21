use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+SecureString")]
cordl_type! {
    #[il2cpp("System.Security", "SecureString", feature = "System+Security+SecureString")]
    class SecureString: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub length: i32,
            pub disposed: bool,
            pub data: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            inst fn Alloc(length: i32, realloc: bool);
            inst fn Decrypt();
            inst fn Dispose();
            inst fn Encrypt();
            inst fn GetBuffer() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New_0();
            ctor fn New_Il2CppObject_i32_1(value: __il::Gc<__il::Il2CppObject>, length: i32);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppObject_i32_1(value: __il::Gc<__il::Il2CppObject>, length: i32) = ".ctor";
            inst fn get_Length() -> i32;
        }
    }
}
